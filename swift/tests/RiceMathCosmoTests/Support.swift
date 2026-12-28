import Foundation
import XCTest

/// The root of the repository: this file is `swift/tests/RiceMathCosmoTests/Support.swift`.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

/// The rows of a table of the oracle data: no comment line, no blank line, no header line.
func tableRows(_ file: String) throws -> [[String]] {
    try readText("tests/fixtures/" + file).split(separator: "\n", omittingEmptySubsequences: true)
        .filter { !$0.hasPrefix("#") && !$0.allSatisfy { $0 == " " } }
        .dropFirst()
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

func real(_ text: String) throws -> Double {
    switch text {
    case "-": return 0
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default: return try XCTUnwrap(Double(text), "not a number: \(text)")
    }
}

func assertClose(
    _ value: Double, _ oracle: Double, _ bound: Double, _ context: String,
    file: StaticString = #filePath, line: UInt = #line
) {
    XCTAssertTrue(
        value.isFinite && abs(value - oracle) <= bound,
        "\(context): \(value) vs \(oracle) bound \(bound)", file: file, line: line)
}

/// The names of the C functions that the headers declare, read when the test runs.
func headerFunctionNames() throws -> [String] {
    var names: [String] = []
    for header in ["ricemath_cosmo.h", "ricemath_cosmo_uncertain.h"] {
        var text = try readText("capi/include/" + header)
        text = text.replacingOccurrences(
            of: "/\\*.*?\\*/", with: "", options: .regularExpression)
        let pattern = try NSRegularExpression(
            pattern: "(?m)^\\s*(?:int32_t|size_t|const char \\*)\\s*(rm_cosmo_\\w+)\\s*\\(")
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}
