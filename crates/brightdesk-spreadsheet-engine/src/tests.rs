use super::*;

fn request(worksheets: Vec<WorksheetInput>) -> CalculationRequest {
    CalculationRequest {
        api_version: SPREADSHEET_ENGINE_API_VERSION,
        date_system: SpreadsheetDateSystem::Excel1900,
        worksheets,
    }
}

fn worksheet(name: &str, cells: Vec<CellInput>) -> WorksheetInput {
    WorksheetInput { name: name.to_owned(), cells }
}

fn cell(row: u32, column: u32, input: &str) -> CellInput {
    CellInput { row, column, input: input.to_owned() }
}

fn value_at<'a>(
    result: &'a CalculationResult,
    worksheet_name: &str,
    row: u32,
    column: u32,
) -> &'a CellValue {
    result
        .worksheets
        .iter()
        .find(|sheet| sheet.name == worksheet_name)
        .and_then(|sheet| {
            sheet
                .cells
                .iter()
                .find(|value| value.row == row && value.column == column)
        })
        .map(|value| &value.value)
        .expect("calculated cell should be present")
}

#[test]
fn calculates_arithmetic_and_formula_dependencies() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(0, 0, "4"), cell(0, 1, "=A1*3")],
    )]))
    .expect("calculation should succeed");

    assert_eq!(
        value_at(&result, "Sheet1", 0, 1),
        &CellValue::Number { value: 12.0 }
    );
}

#[test]
fn calculates_references_across_worksheets() {
    let result = calculate(request(vec![
        worksheet("Inputs", vec![cell(0, 0, "6")]),
        worksheet("Summary", vec![cell(0, 0, "=Inputs!A1*2")]),
    ]))
    .expect("cross-sheet calculation should succeed");

    assert_eq!(
        value_at(&result, "Summary", 0, 0),
        &CellValue::Number { value: 12.0 }
    );
}

#[test]
fn rejects_dynamic_array_formulas_outside_the_native_pilot() {
    let error = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(0, 0, "=SEQUENCE(3)")],
    )]))
    .expect_err("dynamic-array formulas must remain on the Brightdesk JavaScript path");

    assert!(matches!(
        error,
        SpreadsheetEngineError::UnsupportedFormula { .. }
    ));
}

#[test]
fn returns_spreadsheet_errors_using_stable_text_codes() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(0, 0, "=1/0")],
    )]))
    .expect("formula errors should be returned as cell values");

    assert_eq!(
        value_at(&result, "Sheet1", 0, 0),
        &CellValue::Error {
            value: "#DIV/0!".to_owned()
        }
    );
}

#[test]
fn rejects_duplicate_cell_coordinates() {
    let error = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(0, 0, "1"), cell(0, 0, "2")],
    )]))
    .expect_err("duplicate input cells must be rejected");

    assert!(matches!(
        error,
        SpreadsheetEngineError::DuplicateCell {
            worksheet,
            row: 0,
            column: 0
        } if worksheet == "Sheet1"
    ));
}

#[test]
fn rejects_cells_outside_the_grid() {
    let error = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(MAX_ROWS, 0, "1")],
    )]))
    .expect_err("out-of-range row must be rejected");

    assert!(matches!(
        error,
        SpreadsheetEngineError::InvalidCellCoordinates {
            row,
            column: 0,
            ..
        } if row == MAX_ROWS
    ));
}

#[test]
fn rejects_invalid_and_duplicate_worksheet_names() {
    let invalid = calculate(request(vec![worksheet("History", vec![])]))
        .expect_err("reserved worksheet name must be rejected");
    assert!(matches!(
        invalid,
        SpreadsheetEngineError::InvalidWorksheetName { .. }
    ));

    let duplicate = calculate(request(vec![
        worksheet("Inputs", vec![]),
        worksheet("inputs", vec![]),
    ]))
    .expect_err("worksheet names are case-insensitively unique");
    assert!(matches!(
        duplicate,
        SpreadsheetEngineError::InvalidWorksheetName { .. }
    ));
}

#[test]
fn rejects_cell_text_over_the_utf16_limit() {
    let oversized_text = "😀".repeat((MAX_CELL_TEXT_UNITS / 2) + 1);
    let error = calculate(request(vec![worksheet(
        "Sheet1",
        vec![CellInput {
            row: 0,
            column: 0,
            input: oversized_text,
        }],
    )]))
    .expect_err("UTF-16 text length must be bounded");

    assert!(matches!(
        error,
        SpreadsheetEngineError::CellTextTooLong {
            actual,
            limit: MAX_CELL_TEXT_UNITS,
            ..
        } if actual == MAX_CELL_TEXT_UNITS + 1
    ));
}

#[test]
fn rejects_requests_using_an_unknown_contract_version() {
    let mut invalid = request(vec![worksheet("Sheet1", vec![])]);
    invalid.api_version = SPREADSHEET_ENGINE_API_VERSION + 1;
    let error = calculate(invalid).expect_err("unknown API version must be rejected");

    assert!(matches!(
        error,
        SpreadsheetEngineError::UnsupportedApiVersion {
            actual,
            expected: SPREADSHEET_ENGINE_API_VERSION
        } if actual == SPREADSHEET_ENGINE_API_VERSION + 1
    ));
}

#[test]
fn rejects_empty_workbooks_and_requests_over_the_cell_limit() {
    let empty = calculate(request(vec![])).expect_err("empty workbook must be rejected");
    assert_eq!(empty, SpreadsheetEngineError::NoWorksheets);

    let cells = (0..=MAX_WORKBOOK_CELLS)
        .map(|_| cell(0, 0, "1"))
        .collect();
    let error = calculate(request(vec![worksheet("Sheet1", cells)]))
        .expect_err("oversized cell collection must be rejected before calculation");

    assert_eq!(
        error,
        SpreadsheetEngineError::TooManyCells {
            actual: MAX_WORKBOOK_CELLS + 1,
            limit: MAX_WORKBOOK_CELLS
        }
    );
}


#[test]
fn rejects_oversized_array_values_before_copying_them_into_the_response() {
    let value = Value::Array(Arc::new(gridcraft_core::Array::filled(
        1,
        MAX_RESULT_VALUES + 1,
        Value::Empty,
    )));
    let mut total_values = 0;

    let error = to_api_value(
        &value,
        "Sheet1",
        CellRef::new(0, 0),
        0,
        &mut total_values,
    )
    .expect_err("oversized array values must be rejected before response allocation");

    assert_eq!(
        error,
        SpreadsheetEngineError::ResultTooLarge {
            actual: MAX_RESULT_VALUES + 2,
            limit: MAX_RESULT_VALUES
        }
    );
}

#[test]
fn rejects_formula_cell_counts_over_the_native_pilot_budget() {
    let formulas = (0..=MAX_FORMULA_CELLS)
        .map(|column| cell(0, column as u32, "=1"))
        .collect();
    let error = calculate(request(vec![worksheet("Sheet1", formulas)]))
        .expect_err("formula count above the pilot budget must fall back before recalculation");

    assert_eq!(
        error,
        SpreadsheetEngineError::TooManyFormulaCells {
            actual: MAX_FORMULA_CELLS + 1,
            limit: MAX_FORMULA_CELLS
        }
    );
}

#[test]
fn rejects_aggregate_formula_text_over_the_native_pilot_budget() {
    let formula = format!("={}", "1".repeat(22_000));
    let formulas = (0..3)
        .map(|column| cell(0, column, &formula))
        .collect();
    let error = calculate(request(vec![worksheet("Sheet1", formulas)]))
        .expect_err("aggregate formula text above the pilot budget must be rejected");

    assert_eq!(
        error,
        SpreadsheetEngineError::FormulaTextBudgetExceeded {
            actual: formula.encode_utf16().count() * 3,
            limit: MAX_FORMULA_TEXT_UNITS
        }
    );
}

#[test]
fn rejects_whole_column_and_whole_row_formula_references_before_recalculation() {
    for formula in ["=SUM(A:A)", "=SUM(1:100)", "=SUM(Data!A:A)", "=SUM(Data!1:100)", "=SUM(Sheet1:Sheet2!A1:A2)"] {
        let error = calculate(request(vec![worksheet(
            "Sheet1",
            vec![cell(0, 1, formula)],
        )]))
        .expect_err("whole-row and whole-column references exceed the native pilot boundary");

        assert!(matches!(
            error,
            SpreadsheetEngineError::UnsupportedFormula { .. }
        ));
    }
}

#[test]
fn rejects_functions_outside_the_brightdesk_formula_pilot_allowlist() {
    let error = calculate(request(vec![worksheet(
        "Sheet1",
        vec![cell(0, 1, "=ROUND(1.25,1)")],
    )]))
    .expect_err("functions outside the native pilot allowlist must remain on the Brightdesk JavaScript path");

    assert!(matches!(
        error,
        SpreadsheetEngineError::UnsupportedFormula { .. }
    ));
}

#[test]
fn rejects_native_formula_references_when_the_combined_range_budget_is_exceeded() {
    let formulas = (0..5)
        .map(|column| cell(0, column + 1, "=SUM(A1:A250000)"))
        .collect();
    let error = calculate(request(vec![worksheet("Sheet1", formulas)]))
        .expect_err("combined formula range reads must stay within the pilot reference budget");

    assert_eq!(
        error,
        SpreadsheetEngineError::FormulaReferenceBudgetExceeded {
            actual: 1_250_000,
            limit: MAX_FORMULA_REFERENCE_CELLS
        }
    );
}

#[test]
fn calculates_the_brightdesk_supported_aggregate_formula_pilot() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "4"),
            cell(1, 0, "6"),
            cell(0, 1, "=SUM(A1:A2)+2"),
        ],
    )]))
    .expect("bounded SUM formula should be admitted by the pilot");

    assert_eq!(
        value_at(&result, "Sheet1", 0, 1),
        &CellValue::Number { value: 12.0 }
    );
}

#[test]
#[test]
fn count_ignores_reference_errors_and_counta_counts_them() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "=1/0"),
            cell(0, 1, "=COUNT(A1:A1)"),
            cell(0, 2, "=COUNTA(A1:A1)"),
            cell(0, 3, "=SUM(A1:A1)"),
        ],
    )]))
    .expect("Excel-compatible aggregate error handling should succeed");

    let division_error = CellValue::Error {
        value: "#DIV/0!".to_owned(),
    };
    assert_eq!(value_at(&result, "Sheet1", 0, 0), &division_error);
    assert_eq!(
        value_at(&result, "Sheet1", 0, 1),
        &CellValue::Number { value: 0.0 }
    );
    assert_eq!(
        value_at(&result, "Sheet1", 0, 2),
        &CellValue::Number { value: 1.0 }
    );
    assert_eq!(value_at(&result, "Sheet1", 0, 3), &division_error);
}

#[test]
fn coerces_blank_cell_references_to_zero_in_local_and_cross_sheet_arithmetic() {
    let result = calculate(request(vec![
        worksheet("Inputs", vec![]),
        worksheet(
            "Summary",
            vec![
                cell(0, 0, "=A1+1"),
                cell(0, 1, "=Inputs!A1+1"),
                cell(0, 2, "=Inputs!A1*2"),
            ],
        ),
    ]))
    .expect("blank reference arithmetic should be calculated");

    assert_eq!(value_at(&result, "Summary", 0, 0), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Summary", 0, 1), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Summary", 0, 2), &CellValue::Number { value: 0.0 });
}

#[test]
#[test]
fn preserves_numeric_text_reference_rules_across_worksheets() {
    let result = calculate(request(vec![
        worksheet("Inputs", vec![cell(0, 0, "'3")]),
        worksheet(
            "Summary",
            vec![
                cell(0, 0, "=Inputs!A1+1"),
                cell(0, 1, "=SUM(Inputs!A1:A1)"),
                cell(0, 2, "=COUNT(Inputs!A1:A1)"),
                cell(0, 3, "=COUNTA(Inputs!A1:A1)"),
            ],
        ),
    ]))
    .expect("cross-sheet text-number formulas should calculate");

    assert_eq!(value_at(&result, "Summary", 0, 0), &CellValue::Number { value: 4.0 });
    assert_eq!(value_at(&result, "Summary", 0, 1), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Summary", 0, 2), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Summary", 0, 3), &CellValue::Number { value: 1.0 });
}

#[test]
fn coerces_grouped_percent_currency_fraction_and_parenthesized_numeric_text() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "'1,200"),
            cell(0, 1, "=A1+1"),
            cell(0, 2, "=SUM(\"1,200\")"),
            cell(0, 3, "=AVERAGE(\"50%\")"),
            cell(0, 4, "=SUM(\"$5\")"),
            cell(0, 5, "=SUM(\"1 1/2\")"),
            cell(0, 6, "=SUM(\"($5)\")"),
            cell(0, 7, "=COUNT(\"1,200\")"),
            cell(0, 8, "=SUM(A1:A1)"),
            cell(0, 9, "=COUNT(A1:A1)"),
            cell(0, 10, "=COUNTA(A1:A1)"),
        ],
    )]))
    .expect("Excel numeric-text formats should calculate");

    assert_eq!(value_at(&result, "Sheet1", 0, 1), &CellValue::Number { value: 1201.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 2), &CellValue::Number { value: 1200.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 3), &CellValue::Number { value: 0.5 });
    assert_eq!(value_at(&result, "Sheet1", 0, 4), &CellValue::Number { value: 5.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 5), &CellValue::Number { value: 1.5 });
    assert_eq!(value_at(&result, "Sheet1", 0, 6), &CellValue::Number { value: -5.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 7), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 8), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 9), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 10), &CellValue::Number { value: 1.0 });
}

#[test]
fn rejects_malformed_grouping_currency_percent_and_zero_denominator_fraction_text() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "'1,20"),
            cell(0, 1, "=A1+1"),
            cell(0, 2, "'$5%"),
            cell(0, 3, "=A3+1"),
            cell(0, 4, "'1 1/0"),
            cell(0, 5, "=A5+1"),
            cell(0, 6, "=SUM(\"1,20\")"),
            cell(0, 7, "=SUM(\"$5%\")"),
            cell(0, 8, "=SUM(\"1 1/0\")"),
        ],
    )]))
    .expect("malformed numeric text should produce formula errors, not request errors");

    let error = CellValue::Error { value: "#VALUE!".to_owned() };
    for column in [1, 3, 5, 6, 7, 8] {
        assert_eq!(value_at(&result, "Sheet1", 0, column), &error);
    }
}

fn coerces_numeric_text_as_a_scalar_but_skips_it_inside_reference_aggregates() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "'3"),
            cell(0, 1, "=A1+1"),
            cell(0, 2, "=SUM(A1:A1)"),
            cell(0, 3, "=COUNT(A1:A1)"),
            cell(0, 4, "=COUNTA(A1:A1)"),
            cell(0, 5, "=SUM(\"3\")"),
            cell(0, 6, "=COUNT(\"3\")"),
            cell(0, 7, "=COUNTA(\"\")"),
            cell(0, 8, "=SUM(\"text\")"),
        ],
    )]))
    .expect("numeric text and aggregate references should be calculated");

    assert_eq!(value_at(&result, "Sheet1", 0, 1), &CellValue::Number { value: 4.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 2), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 3), &CellValue::Number { value: 0.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 4), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 5), &CellValue::Number { value: 3.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 6), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Sheet1", 0, 7), &CellValue::Number { value: 1.0 });
    assert_eq!(
        value_at(&result, "Sheet1", 0, 8),
        &CellValue::Error { value: "#VALUE!".to_owned() }
    );
}

fn calculates_all_six_brightdesk_supported_aggregate_functions() {
    let result = calculate(request(vec![worksheet(
        "Sheet1",
        vec![
            cell(0, 0, "1"),
            cell(1, 0, "2"),
            cell(2, 0, "3"),
            cell(3, 0, "text"),
            cell(0, 1, "=SUM(A1:A3)"),
            cell(1, 1, "=AVERAGE(A1:A3)"),
            cell(2, 1, "=MIN(A1:A3)"),
            cell(3, 1, "=MAX(A1:A3)"),
            cell(4, 1, "=COUNT(A1:A4)"),
            cell(5, 1, "=COUNTA(A1:A4)"),
        ],
    )]))
    .expect("all six existing Brightdesk aggregate functions should be supported");

    assert_eq!(value_at(&result, "Sheet1", 0, 1), &CellValue::Number { value: 6.0 });
    assert_eq!(value_at(&result, "Sheet1", 1, 1), &CellValue::Number { value: 2.0 });
    assert_eq!(value_at(&result, "Sheet1", 2, 1), &CellValue::Number { value: 1.0 });
    assert_eq!(value_at(&result, "Sheet1", 3, 1), &CellValue::Number { value: 3.0 });
    assert_eq!(value_at(&result, "Sheet1", 4, 1), &CellValue::Number { value: 3.0 });
    assert_eq!(value_at(&result, "Sheet1", 5, 1), &CellValue::Number { value: 4.0 });
}

#[test]
fn calculates_aggregate_ranges_across_worksheets() {
    let result = calculate(request(vec![
        worksheet(
            "Inputs",
            vec![cell(0, 0, "6"), cell(1, 0, "3")],
        ),
        worksheet(
            "Summary",
            vec![cell(0, 0, "=SUM(Inputs!A1:A2)")],
        ),
    ]))
    .expect("a bounded aggregate over another worksheet should calculate");

    assert_eq!(
        value_at(&result, "Summary", 0, 0),
        &CellValue::Number { value: 9.0 }
    );
}
