import Foundation
import XCTest

/// Each function of the C headers needs a call in the wrapper or a line in
/// `swift/not-in-this-package.tsv` (function, tab, reason). The names come from the headers.
final class CoverageTests: XCTestCase {
    func wrapperText() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathCosmo")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper file")
        return try files.map { try readText("swift/Sources/RiceMathCosmo/" + $0) }.joined(separator: "\n")
    }

    func excluded() throws -> [String: String] {
        var table: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.isEmpty { continue }
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line needs a function, a tab and a reason: \(line)")
            if parts.count == 2 { table[parts[0]] = parts[1] }
        }
        return table
    }

    func testEachHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "the test found no function in the C headers")
        let wrapper = try wrapperText()
        let reasons = try excluded()
        var missing: [String] = []
        for name in names {
            if wrapper.contains(name + "(") { continue }
            if let reason = reasons[name], !reason.isEmpty {
                print("not in this package: \(name): \(reason)")
                continue
            }
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
    }

    func testTheReasonTableNamesOnlyHeaderFunctions() throws {
        let names = Set(try headerFunctionNames())
        for name in try excluded().keys {
            XCTAssertTrue(names.contains(name), "swift/not-in-this-package.tsv names \(name), not in the headers")
        }
    }

    func testEachSwiftNameIsUnique() throws {
        let names = try headerFunctionNames()
        XCTAssertEqual(Set(names).count, names.count, "a name is in the headers twice")
    }
}
