//! Local Node-API bridge for the Brightdesk spreadsheet calculation engine.
//!
//! The bridge accepts and returns versioned JSON. It performs no file or network access.

use brightdesk_spreadsheet_engine::{
    CalculationRequest, CalculationResult, MAX_REQUEST_BYTES, SPREADSHEET_ENGINE_API_VERSION,
    calculate,
};
use napi_derive::napi;
use std::io::{self, Write};

/// Keep serialized results bounded to the same maximum size as native JSON requests.
pub const MAX_RESULT_JSON_BYTES: usize = MAX_REQUEST_BYTES;

struct BoundedJsonWriter {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}

impl BoundedJsonWriter {
    fn new(limit: usize) -> Self {
        Self { bytes: Vec::new(), limit, exceeded: false }
    }
}

impl Write for BoundedJsonWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if buffer.len() > self.limit.saturating_sub(self.bytes.len()) {
            self.exceeded = true;
            return Err(io::Error::other(
                "serialized spreadsheet result exceeds the configured byte limit",
            ));
        }
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn serialize_result_json_with_limit(
    result: &CalculationResult,
    limit: usize,
) -> napi::Result<String> {
    let mut writer = BoundedJsonWriter::new(limit);
    if let Err(error) = serde_json::to_writer(&mut writer, result) {
        if writer.exceeded {
            return Err(napi::Error::from_reason(format!(
                "Spreadsheet result exceeds the {limit}-byte JSON output limit."
            )));
        }
        return Err(napi::Error::from_reason(format!(
            "Could not encode spreadsheet result JSON: {error}"
        )));
    }

    String::from_utf8(writer.bytes)
        .map_err(|error| napi::Error::from_reason(format!(
            "Could not encode spreadsheet result as UTF-8: {error}"
        )))
}

fn serialize_result_json(result: &CalculationResult) -> napi::Result<String> {
    serialize_result_json_with_limit(result, MAX_RESULT_JSON_BYTES)
}

#[napi(object)]
pub struct SpreadsheetEngineInfo {
    pub name: String,
    #[napi(js_name = "apiVersion")]
    pub api_version: u32,
    #[napi(js_name = "networkAccess")]
    pub network_access: bool,
    #[napi(js_name = "localProcessing")]
    pub local_processing: bool,
}

/// Calculates one in-memory workbook from versioned JSON and returns versioned JSON.
///
/// The byte-size check happens before JSON deserialization so an oversized JavaScript
/// string is rejected before it can allocate a workbook request.
#[napi(js_name = "calculateWorkbook")]
pub fn calculate_workbook(request_json: String) -> napi::Result<String> {
    if request_json.len() > MAX_REQUEST_BYTES {
        return Err(napi::Error::from_reason(format!(
            "Spreadsheet request exceeds the {MAX_REQUEST_BYTES}-byte JSON input limit."
        )));
    }

    let request: CalculationRequest = serde_json::from_str(&request_json)
        .map_err(|error| napi::Error::from_reason(format!("Invalid spreadsheet request JSON: {error}")))?;

    let result = calculate(request).map_err(|error| napi::Error::from_reason(error.to_string()))?;

    serialize_result_json(&result)
}

/// Static information about the loaded local engine. This call performs no calculation.
#[napi(js_name = "spreadsheetEngineInfo")]
pub fn spreadsheet_engine_info() -> SpreadsheetEngineInfo {
    SpreadsheetEngineInfo {
        name: "Brightdesk Spreadsheet Engine".to_owned(),
        api_version: SPREADSHEET_ENGINE_API_VERSION,
        network_access: false,
        local_processing: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brightdesk_spreadsheet_engine::SpreadsheetDateSystem;

    #[test]
    fn node_api_bridge_calculates_and_serializes_a_workbook() {
        let request = r#"{
            "api_version": 1,
            "date_system": "excel_1900",
            "worksheets": [{
                "name": "Sheet1",
                "cells": [
                    {"row": 0, "column": 0, "input": "5"},
                    {"row": 0, "column": 1, "input": "=A1+2"}
                ]
            }]
        }"#;

        let response = calculate_workbook(request.to_owned())
            .expect("the local native bridge should calculate the workbook");
        let json: serde_json::Value =
            serde_json::from_str(&response).expect("the native bridge should return valid JSON");

        assert_eq!(json["api_version"], SPREADSHEET_ENGINE_API_VERSION);
        assert_eq!(json["worksheets"][0]["cells"][1]["value"]["type"], "number");
        assert_eq!(json["worksheets"][0]["cells"][1]["value"]["value"], 7.0);
    }


    #[test]
    #[test]
    fn serialized_result_json_is_rejected_before_exceeding_its_byte_limit() {
        let result = CalculationResult {
            api_version: SPREADSHEET_ENGINE_API_VERSION,
            worksheets: vec![brightdesk_spreadsheet_engine::WorksheetResult {
                name: "Sheet1".to_owned(),
                cells: vec![brightdesk_spreadsheet_engine::CellResult {
                    row: 0,
                    column: 0,
                    value: brightdesk_spreadsheet_engine::CellValue::Text {
                        value: "x".repeat(128),
                    },
                }],
            }],
        };

        let error = serialize_result_json_with_limit(&result, 32)
            .expect_err("a result larger than the explicit byte budget must be rejected");
        assert!(error.to_string().contains("32-byte JSON output limit"));
    }

    #[test]
    fn serialized_result_json_accepts_results_within_its_byte_limit() {
        let result: CalculationResult = serde_json::from_str(
            r#"{"api_version":1,"worksheets":[{"name":"Sheet1","cells":[{"row":0,"column":0,"value":{"type":"number","value":7.0}}]}]}"#
        )
        .expect("the bounded result fixture should deserialize");

        let encoded = serialize_result_json_with_limit(&result, 1024)
            .expect("a result within the byte budget should serialize");
        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("the serialized result should be valid JSON");
        assert_eq!(decoded["worksheets"][0]["cells"][0]["value"]["value"], 7.0);
    }

    #[test]
    fn bridge_rejects_malformed_json_without_exposing_a_partial_result() {
        assert!(calculate_workbook("{not json}".to_owned()).is_err());
    }


    #[test]
    fn calculation_request_preserves_exact_excel_date_system_wire_names() {
        let request_json = r#"{
            "api_version": 1,
            "date_system": "excel_1904",
            "worksheets": [{ "name": "Dates", "cells": [] }]
        }"#;
        let request: CalculationRequest = serde_json::from_str(request_json)
            .expect("the Sheets excel_1904 contract value must deserialize");

        assert_eq!(request.date_system, SpreadsheetDateSystem::Excel1904);
        let serialized = serde_json::to_string(&request)
            .expect("the date-system request must serialize");
        assert!(serialized.contains("\"date_system\":\"excel_1904\""));
    }

    #[test]
    fn engine_info_identifies_local_processing_and_api_version() {
        let info = spreadsheet_engine_info();
        assert_eq!(info.name, "Brightdesk Spreadsheet Engine");
        assert_eq!(info.api_version, SPREADSHEET_ENGINE_API_VERSION);
        assert!(!info.network_access);
        assert!(info.local_processing);
    }
    
    #[test]
    fn calculation_request_preserves_exact_excel_1900_date_system_wire_name() {
        let request_json = r#"{
            "api_version": 1,
            "date_system": "excel_1900",
            "worksheets": [{ "name": "Dates", "cells": [] }]
        }"#;
        let request: CalculationRequest = serde_json::from_str(request_json)
            .expect("the Sheets excel_1900 contract value must deserialize");

        assert_eq!(request.date_system, SpreadsheetDateSystem::Excel1900);
        let serialized = serde_json::to_string(&request)
            .expect("the date-system request must serialize");
        assert!(serialized.contains("\"date_system\":\"excel_1900\""));
    }
}
