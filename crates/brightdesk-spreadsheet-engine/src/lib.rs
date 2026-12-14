//! Brightdesk-owned, versioned spreadsheet calculation boundary.
//!
//! Brightdesk owns the request and response types. GridCraft types remain private to
//! this crate and are never exposed as the long-term product API.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use gridcraft_calc::Calc;
use gridcraft_core::{
    CellRef, MAX_CELL_CHARS, MAX_COLS, MAX_ROWS, Value,
    date::DateSystem,
    parse::{parse_input, starts_formula},
};
use gridcraft_formula::{BinOp, Expr, RefKind, SheetSel, UnOp};
use gridcraft_model::{Cell, Formula, Sheet, Workbook};
use serde::{Deserialize, Serialize};

/// Version of the stable Brightdesk spreadsheet-engine request and response contract.
pub const SPREADSHEET_ENGINE_API_VERSION: u32 = 1;

/// Maximum number of worksheets accepted from one calculation request.
pub const MAX_WORKSHEETS: usize = 256;
/// Maximum number of input or calculated worksheet cells in one workbook.
pub const MAX_WORKBOOK_CELLS: usize = 250_000;
/// Maximum estimated request size, matching the Brightdesk Sheets project-file boundary.
pub const MAX_REQUEST_BYTES: usize = 50 * 1024 * 1024;
/// Maximum cell text length in UTF-16 code units.
pub const MAX_CELL_TEXT_UNITS: usize = MAX_CELL_CHARS as usize;
/// Maximum formula cells admitted by the first experimental native-calculation pilot.
pub const MAX_FORMULA_CELLS: usize = 512;
/// Maximum combined UTF-16 formula source accepted by the first native-calculation pilot.
pub const MAX_FORMULA_TEXT_UNITS: usize = 65_536;
/// Maximum number of worksheet cells referenced by all formulas in the first native pilot.
pub const MAX_FORMULA_REFERENCE_CELLS: u64 = 1_000_000;
/// Maximum cells in an individual formula range, matching Brightdesk Sheets' formula limit.
pub const MAX_FORMULA_RANGE_CELLS: u64 = 250_000;
/// Maximum number of nested values returned, including array elements.
pub const MAX_RESULT_VALUES: usize = MAX_WORKBOOK_CELLS;
/// Maximum nesting depth in a returned array value.
pub const MAX_RESULT_ARRAY_DEPTH: usize = 32;

/// Workbook date system used when interpreting entered values and formulas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpreadsheetDateSystem {
    #[default]
    #[serde(rename = "excel_1900")]
    Excel1900,
    #[serde(rename = "excel_1904")]
    Excel1904,
}

/// One cell's typed input. Formulas use the normal spreadsheet leading '=' syntax.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellInput {
    pub row: u32,
    pub column: u32,
    pub input: String,
}

/// One worksheet in the request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorksheetInput {
    pub name: String,
    pub cells: Vec<CellInput>,
}

/// A complete, bounded calculation request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalculationRequest {
    pub api_version: u32,
    #[serde(default)]
    pub date_system: SpreadsheetDateSystem,
    pub worksheets: Vec<WorksheetInput>,
}

/// Calculated scalar, error, or dynamic-array value in Brightdesk's API vocabulary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CellValue {
    Empty,
    Number { value: f64 },
    Text { value: String },
    Boolean { value: bool },
    Error { value: String },
    Array {
        rows: usize,
        columns: usize,
        values: Vec<CellValue>,
    },
}

/// One calculated cell. Coordinates are zero-based, matching the Engine API.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CellResult {
    pub row: u32,
    pub column: u32,
    pub value: CellValue,
}

/// One worksheet in the calculation response.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorksheetResult {
    pub name: String,
    pub cells: Vec<CellResult>,
}

/// Successful calculation response.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalculationResult {
    pub api_version: u32,
    pub worksheets: Vec<WorksheetResult>,
}

/// Rejected input or result from the bounded Brightdesk spreadsheet boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpreadsheetEngineError {
    UnsupportedApiVersion { actual: u32, expected: u32 },
    NoWorksheets,
    TooManyWorksheets { actual: usize, limit: usize },
    TooManyCells { actual: usize, limit: usize },
    RequestTooLarge { actual: usize, limit: usize },
    InvalidWorksheetName { name: String, reason: String },
    DuplicateCell { worksheet: String, row: u32, column: u32 },
    InvalidCellCoordinates { worksheet: String, row: u32, column: u32 },
    CellTextTooLong { worksheet: String, row: u32, column: u32, actual: usize, limit: usize },
    TooManyFormulaCells { actual: usize, limit: usize },
    FormulaTextBudgetExceeded { actual: usize, limit: usize },
    FormulaReferenceBudgetExceeded { actual: u64, limit: u64 },
    UnsupportedFormula { worksheet: String, row: u32, column: u32 },
    ResultTooLarge { actual: usize, limit: usize },
    ResultValueTooComplex { worksheet: String, row: u32, column: u32 },
    MalformedResultValue { worksheet: String, row: u32, column: u32 },
}

impl fmt::Display for SpreadsheetEngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedApiVersion { actual, expected } => {
                write!(f, "Unsupported spreadsheet API version {actual}; expected {expected}.")
            }
            Self::NoWorksheets => f.write_str("A calculation request must contain at least one worksheet."),
            Self::TooManyWorksheets { actual, limit } => {
                write!(f, "The workbook has {actual} worksheets; the limit is {limit}.")
            }
            Self::TooManyCells { actual, limit } => {
                write!(f, "The workbook has {actual} input cells; the limit is {limit}.")
            }
            Self::RequestTooLarge { actual, limit } => {
                write!(f, "The calculation request is about {actual} bytes; the limit is {limit}.")
            }
            Self::InvalidWorksheetName { name, reason } => {
                write!(f, "Worksheet name '{name}' is invalid: {reason}")
            }
            Self::DuplicateCell { worksheet, row, column } => {
                write!(f, "Worksheet '{worksheet}' contains cell ({row}, {column}) more than once.")
            }
            Self::InvalidCellCoordinates { worksheet, row, column } => {
                write!(f, "Cell ({row}, {column}) is outside worksheet '{worksheet}'.")
            }
            Self::CellTextTooLong { worksheet, row, column, actual, limit } => {
                write!(f, "Cell ({row}, {column}) on '{worksheet}' has {actual} UTF-16 units; the limit is {limit}.")
            }
            Self::TooManyFormulaCells { actual, limit } => {
                write!(f, "The workbook has {actual} formula cells; the experimental native-calculation limit is {limit}.")
            }
            Self::FormulaTextBudgetExceeded { actual, limit } => {
                write!(f, "The workbook has {actual} UTF-16 formula text units; the experimental native-calculation limit is {limit}.")
            }
            Self::FormulaReferenceBudgetExceeded { actual, limit } => {
                write!(f, "The formulas reference {actual} worksheet cells in total; the experimental native-calculation limit is {limit}.")
            }
            Self::UnsupportedFormula { worksheet, row, column } => {
                write!(f, "The formula at ({row}, {column}) on '{worksheet}' is outside the Brightdesk native calculation pilot.")
            }
            Self::ResultTooLarge { actual, limit } => {
                write!(f, "The calculated result contains {actual} cells or values; the limit is {limit}.")
            }
            Self::ResultValueTooComplex { worksheet, row, column } => {
                write!(f, "The calculated value at ({row}, {column}) on '{worksheet}' is nested too deeply.")
            }
            Self::MalformedResultValue { worksheet, row, column } => {
                write!(f, "The calculated value at ({row}, {column}) on '{worksheet}' is malformed.")
            }
        }
    }
}

impl std::error::Error for SpreadsheetEngineError {}

/// Calculates an in-memory workbook without file, network, or operating-system access.
///
/// This first API intentionally accepts only typed cell inputs and returns calculated values.
/// Workbook persistence, UI, undo/redo, XLSX import/export, charts, and printing remain owned by
/// their Brightdesk product/shared repositories.
pub fn calculate(request: CalculationRequest) -> Result<CalculationResult, SpreadsheetEngineError> {
    if request.api_version != SPREADSHEET_ENGINE_API_VERSION {
        return Err(SpreadsheetEngineError::UnsupportedApiVersion {
            actual: request.api_version,
            expected: SPREADSHEET_ENGINE_API_VERSION,
        });
    }
    if request.worksheets.is_empty() {
        return Err(SpreadsheetEngineError::NoWorksheets);
    }
    if request.worksheets.len() > MAX_WORKSHEETS {
        return Err(SpreadsheetEngineError::TooManyWorksheets {
            actual: request.worksheets.len(),
            limit: MAX_WORKSHEETS,
        });
    }

    let input_cell_count = request.worksheets.iter().fold(0usize, |total, worksheet| {
        total.saturating_add(worksheet.cells.len())
    });
    if input_cell_count > MAX_WORKBOOK_CELLS {
        return Err(SpreadsheetEngineError::TooManyCells {
            actual: input_cell_count,
            limit: MAX_WORKBOOK_CELLS,
        });
    }

    let mut request_bytes = 0usize;
    let mut formula_count = 0usize;
    let mut formula_text_units = 0usize;
    let mut formula_reference_cells = 0u64;
    let mut workbook = Workbook::new();
    workbook.sheets.clear();
    workbook.date_system = match request.date_system {
        SpreadsheetDateSystem::Excel1900 => DateSystem::D1900,
        SpreadsheetDateSystem::Excel1904 => DateSystem::D1904,
    };

    for worksheet in &request.worksheets {
        request_bytes = request_bytes
            .saturating_add(32)
            .saturating_add(worksheet.name.len());
        ensure_request_size(request_bytes)?;

        workbook
            .check_sheet_name(&worksheet.name, None)
            .map_err(|reason| SpreadsheetEngineError::InvalidWorksheetName {
                name: worksheet.name.clone(),
                reason,
            })?;

        workbook.sheets.push(Arc::new(Sheet::new(worksheet.name.clone())));
        let sheet_index = workbook.sheets.len() - 1;
        let mut seen_cells = BTreeSet::new();

        for input in &worksheet.cells {
            request_bytes = request_bytes
                .saturating_add(32)
                .saturating_add(input.input.len());
            ensure_request_size(request_bytes)?;

            let address = CellRef::new(input.row, input.column);
            if input.row >= MAX_ROWS || input.column >= MAX_COLS || !address.is_valid() {
                return Err(SpreadsheetEngineError::InvalidCellCoordinates {
                    worksheet: worksheet.name.clone(),
                    row: input.row,
                    column: input.column,
                });
            }

            if !seen_cells.insert(address) {
                return Err(SpreadsheetEngineError::DuplicateCell {
                    worksheet: worksheet.name.clone(),
                    row: input.row,
                    column: input.column,
                });
            }

            let text_units = input.input.encode_utf16().count();
            if text_units > MAX_CELL_TEXT_UNITS {
                return Err(SpreadsheetEngineError::CellTextTooLong {
                    worksheet: worksheet.name.clone(),
                    row: input.row,
                    column: input.column,
                    actual: text_units,
                    limit: MAX_CELL_TEXT_UNITS,
                });
            }

            if starts_formula(&input.input) {
                formula_count = formula_count.saturating_add(1);
                if formula_count > MAX_FORMULA_CELLS {
                    return Err(SpreadsheetEngineError::TooManyFormulaCells {
                        actual: formula_count,
                        limit: MAX_FORMULA_CELLS,
                    });
                }
                formula_text_units = formula_text_units.saturating_add(text_units);
                if formula_text_units > MAX_FORMULA_TEXT_UNITS {
                    return Err(SpreadsheetEngineError::FormulaTextBudgetExceeded {
                        actual: formula_text_units,
                        limit: MAX_FORMULA_TEXT_UNITS,
                    });
                }
                let expression = input.input.strip_prefix('=').unwrap_or(&input.input);
                let parsed = gridcraft_formula::parse(expression).map_err(|_| {
                    SpreadsheetEngineError::UnsupportedFormula {
                        worksheet: worksheet.name.clone(),
                        row: input.row,
                        column: input.column,
                    }
                })?;
                validate_pilot_formula(
                    &parsed,
                    &worksheet.name,
                    input.row,
                    input.column,
                    &mut formula_reference_cells,
                )?;
            }

            let cell = if starts_formula(&input.input) {
                Cell::formula(Formula::new(&input.input))
            } else {
                Cell::value(parse_input(&input.input, workbook.date_system).value)
            };

            let sheet = workbook
                .sheet_mut(sheet_index)
                .ok_or(SpreadsheetEngineError::NoWorksheets)?;
            sheet.cells.set(address, cell);
        }
    }

    let mut calc = Calc::new();
    calc.recalc_all(&mut workbook);

    let mut total_result_cells = 0usize;
    let mut total_result_values = 0usize;
    let mut worksheets = Vec::with_capacity(workbook.sheets.len());

    for sheet_index in 0..workbook.sheets.len() {
        let sheet = workbook
            .sheet(sheet_index)
            .ok_or(SpreadsheetEngineError::NoWorksheets)?;
        let mut values = BTreeMap::<CellRef, Value>::new();

        for (address, _) in sheet.cells.iter() {
            values.insert(address, sheet.value(address));
        }
        for (address, value) in &sheet.spill {
            values.entry(*address).or_insert_with(|| value.clone());
        }

        total_result_cells = total_result_cells.saturating_add(values.len());
        if total_result_cells > MAX_WORKBOOK_CELLS {
            return Err(SpreadsheetEngineError::ResultTooLarge {
                actual: total_result_cells,
                limit: MAX_WORKBOOK_CELLS,
            });
        }

        let mut cells = Vec::with_capacity(values.len());
        for (address, value) in values {
            let value = to_api_value(
                &value,
                &sheet.name,
                address,
                0,
                &mut total_result_values,
            )?;
            cells.push(CellResult {
                row: address.row,
                column: address.col,
                value,
            });
        }

        worksheets.push(WorksheetResult {
            name: sheet.name.clone(),
            cells,
        });
    }

    Ok(CalculationResult {
        api_version: SPREADSHEET_ENGINE_API_VERSION,
        worksheets,
    })
}


fn validate_pilot_formula(
    expression: &Expr,
    worksheet: &str,
    row: u32,
    column: u32,
    total_reference_cells: &mut u64,
) -> Result<(), SpreadsheetEngineError> {
    let mut unsupported = false;
    let mut local_reference_cells = 0u64;

    expression.walk(&mut |node| {
        if unsupported {
            return;
        }
        match node {
            Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) => {}
            Expr::Ref(reference) => {
                if matches!(&reference.sheet, SheetSel::Span(_, _)) {
                    unsupported = true;
                    return;
                }
                let cells = match &reference.kind {
                    RefKind::Cell(_) => 1,
                    RefKind::Range(start, end) => {
                        let rows = u64::from(start.row.abs_diff(end.row)) + 1;
                        let columns = u64::from(start.col.abs_diff(end.col)) + 1;
                        let cells = rows.saturating_mul(columns);
                        if cells > MAX_FORMULA_RANGE_CELLS {
                            unsupported = true;
                            return;
                        }
                        cells
                    }
                    RefKind::Rows(_, _, _, _) | RefKind::Cols(_, _, _, _) => {
                        unsupported = true;
                        return;
                    }
                };
                local_reference_cells = local_reference_cells.saturating_add(cells);
            }
            Expr::Unary(operator, _) => {
                if !matches!(*operator, UnOp::Neg | UnOp::Plus) {
                    unsupported = true;
                }
            }
            Expr::Binary(operator, _, _) => {
                if !matches!(*operator, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div) {
                    unsupported = true;
                }
            }
            Expr::Call(name, _) => {
                if !matches!(name.as_str(), "SUM" | "AVERAGE" | "MIN" | "MAX" | "COUNT" | "COUNTA") {
                    unsupported = true;
                }
            }
            // Named ranges, table references, array constants, lambdas/invocation,
            // union/intersection and omitted arguments are outside the current Sheets pilot.
            Expr::Error(_)
            | Expr::Array(_)
            | Expr::Name(_)
            | Expr::Struct(_)
            | Expr::Invoke(_, _)
            | Expr::Missing => unsupported = true,
            Expr::Paren(_) => {}
        }
    });

    if unsupported {
        return Err(SpreadsheetEngineError::UnsupportedFormula {
            worksheet: worksheet.to_owned(),
            row,
            column,
        });
    }

    let next_total = (*total_reference_cells).saturating_add(local_reference_cells);
    if next_total > MAX_FORMULA_REFERENCE_CELLS {
        return Err(SpreadsheetEngineError::FormulaReferenceBudgetExceeded {
            actual: next_total,
            limit: MAX_FORMULA_REFERENCE_CELLS,
        });
    }
    *total_reference_cells = next_total;
    Ok(())
}

fn ensure_request_size(actual: usize) -> Result<(), SpreadsheetEngineError> {
    if actual > MAX_REQUEST_BYTES {
        return Err(SpreadsheetEngineError::RequestTooLarge {
            actual,
            limit: MAX_REQUEST_BYTES,
        });
    }
    Ok(())
}

fn to_api_value(
    value: &Value,
    worksheet: &str,
    address: CellRef,
    depth: usize,
    total_values: &mut usize,
) -> Result<CellValue, SpreadsheetEngineError> {
    *total_values = total_values.saturating_add(1);
    if *total_values > MAX_RESULT_VALUES {
        return Err(SpreadsheetEngineError::ResultTooLarge {
            actual: *total_values,
            limit: MAX_RESULT_VALUES,
        });
    }
    if depth > MAX_RESULT_ARRAY_DEPTH {
        return Err(SpreadsheetEngineError::ResultValueTooComplex {
            worksheet: worksheet.to_owned(),
            row: address.row,
            column: address.col,
        });
    }

    match value {
        Value::Empty => Ok(CellValue::Empty),
        Value::Number(number) => Ok(CellValue::Number { value: *number }),
        Value::Text(text) => Ok(CellValue::Text { value: text.to_string() }),
        Value::Bool(boolean) => Ok(CellValue::Boolean { value: *boolean }),
        Value::Error(error) => Ok(CellValue::Error { value: error.as_str().to_owned() }),
        Value::Array(array) => {
            if !value.is_well_formed() {
                return Err(SpreadsheetEngineError::MalformedResultValue {
                    worksheet: worksheet.to_owned(),
                    row: address.row,
                    column: address.col,
                });
            }

            // Count and reject the complete nested array before allocating its response copy.
            // The evaluator has already produced this array, but this keeps serialization bounded
            // and avoids a second large allocation for results Brightdesk cannot return.
            let remaining_values = MAX_RESULT_VALUES.saturating_sub(*total_values);
            if array.data.len() > remaining_values {
                return Err(SpreadsheetEngineError::ResultTooLarge {
                    actual: total_values.saturating_add(array.data.len()),
                    limit: MAX_RESULT_VALUES,
                });
            }

            let mut values = Vec::with_capacity(array.data.len());
            for item in &array.data {
                values.push(to_api_value(
                    item,
                    worksheet,
                    address,
                    depth + 1,
                    total_values,
                )?);
            }
            Ok(CellValue::Array {
                rows: array.rows,
                columns: array.cols,
                values,
            })
        }
    }
}

#[cfg(test)]
mod tests;
