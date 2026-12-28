import Foundation
import XCTest

@testable import RiceMathCosmo

private final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [Double] = []
    func add(_ value: Double) {
        lock.lock()
        items.append(value)
        lock.unlock()
    }
    var values: [Double] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

final class BehaviorTests: XCTestCase {
    let model = Params.flat(h0: 70.0, om0: 0.3)

    func testErrorFields() {
        XCTAssertThrowsError(try Cosmo.comovingDistance(model, -1.0)) { error in
            guard let e = error as? CosmoError else { return XCTFail("not a CosmoError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "z")
            XCTAssertEqual(e.position, 1)
            XCTAssertEqual(e.code, 1 + 256 * 2)
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertTrue(e.description.contains("invalidInput"))
        }
    }

    func testBadModelNamesTheField() {
        let bad = Params.flat(h0: -5.0, om0: 0.3)
        XCTAssertThrowsError(try Cosmo.eFunction(bad, 0.5)) { error in
            XCTAssertEqual((error as? CosmoError)?.kind, .invalidInput)
            XCTAssertEqual((error as? CosmoError)?.field, "h0")
        }
        XCTAssertThrowsError(try Cosmo.model(bad))
    }

    func testCallsWorkAfterAnError() throws {
        let before = try Cosmo.comovingDistance(model, 0.5)
        XCTAssertThrowsError(try Cosmo.comovingDistance(model, Double.nan))
        XCTAssertThrowsError(try Cosmo.comovingDistance(model, -2.0))
        let after = try Cosmo.comovingDistance(model, 0.5)
        XCTAssertEqual(before.bitPattern, after.bitPattern)
    }

    func testFourThreads() throws {
        let expected = try Cosmo.comovingDistance(model, 1.0)
        let results = Collector()
        let errors = Collector()
        let params = model
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                if let v = try? Cosmo.comovingDistance(params, 1.0) { results.add(v) }
                if (try? Cosmo.comovingDistance(params, -1.0)) == nil { errors.add(1) }
            }
        }
        XCTAssertEqual(results.values.count, 800)
        XCTAssertEqual(errors.values.count, 800)
        XCTAssertTrue(results.values.allSatisfy { $0.bitPattern == expected.bitPattern })
    }

    func testUncertainValueEqualsPlainBits() throws {
        let plain = try Cosmo.comovingDistance(model, 0.5)
        let exact = ParamsU(h0: Measured(70.0), om0: Measured(0.3))
        let result = try Cosmo.comovingDistance(exact, Measured(0.5, stdDev: 0.02))
        XCTAssertEqual(result.value.bitPattern, plain.bitPattern)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertTrue(result.note.isNone)
        let single = try Cosmo.comovingDistance(
            ParamsF32U(h0: MeasuredF32(70), om0: MeasuredF32(0.3)), MeasuredF32(0.5, stdDev: 0.02))
        XCTAssertEqual(Double(single.value), plain, accuracy: plain * 1e-5)
    }

    func testUncertainWithNoModelFunction() throws {
        let result = try Cosmo.transferEh98(
            Measured(0.1, stdDev: 0.01), Measured(0.3), Measured(0.05), Measured(0.7),
            Measured(2.725))
        let plain = try Cosmo.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725)
        XCTAssertEqual(result.value.bitPattern, plain.bitPattern)
    }

    func testBadStdDevIsAnError() {
        let exact = ParamsU(h0: Measured(70.0), om0: Measured(0.3))
        XCTAssertThrowsError(try Cosmo.comovingDistance(exact, Measured(0.5, stdDev: -1))) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .badStdDev)
        }
    }

    func testPropagateWithArrays() throws {
        let values = [70.0, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 0.5]
        let sd = [1.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.02]
        let result = try Cosmo.comovingDistancePropagate(model, values: values, stdDevs: sd)
        let plain = try Cosmo.comovingDistance(model, 0.5)
        XCTAssertEqual(result.value.bitPattern, plain.bitPattern)
        XCTAssertEqual(result.gradient.count, 8)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertTrue(result.gradient.allSatisfy { $0.isFinite })
        let identity = (0..<8).flatMap { i in (0..<8).map { j in i == j ? 1.0 : 0.0 } }
        let correlated = try Cosmo.comovingDistancePropagate(
            model, values: values, stdDevs: sd, correlation: identity)
        XCTAssertEqual(correlated.stdDev, result.stdDev, accuracy: result.stdDev * 1e-12)
    }

    func testPropagateRejectsAWrongLength() {
        XCTAssertThrowsError(
            try Cosmo.comovingDistancePropagate(model, values: [70.0], stdDevs: [1.0])
        ) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .invalidInput)
            XCTAssertEqual(($0 as? CosmoError)?.field, "values")
        }
        let values = [70.0, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 0.5]
        XCTAssertThrowsError(
            try Cosmo.comovingDistancePropagate(
                model, values: values, stdDevs: values, correlation: [1.0])
        ) {
            XCTAssertEqual(($0 as? CosmoError)?.field, "corr")
        }
    }

    func testHaloAndStructureCalls() throws {
        let radius = try Cosmo.haloRadiusKpc(model, 0.0, 1.0e12, 200.0)
        XCTAssertEqual(radius, 206.28, accuracy: 0.01)
        let c = try Cosmo.haloConcentration("duffy2008_200c_full_z0_2", 2.0e12, 0.0)
        XCTAssertEqual(c, 5.71, accuracy: 0.01)
        XCTAssertThrowsError(try Cosmo.haloConcentration("no such relation", 2.0e12, 0.0)) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .invalidInput)
        }
        XCTAssertTrue(try Cosmo.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725).isFinite)
        XCTAssertTrue(try Cosmo.recombinationRedshiftHs96(0.0224, 0.14).isFinite)
        XCTAssertTrue(try Cosmo.dragRedshiftEh98(0.0224, 0.14).isFinite)
    }

    func testNamedSets() throws {
        XCTAssertGreaterThan(Cosmo.setCount(), 0)
        let key = try Cosmo.setKey(0)
        XCTAssertFalse(key.isEmpty)
        let values = try Cosmo.setValuesOf(key)
        XCTAssertGreaterThan(values.h0.value, 0)
        let params = try Cosmo.setParams(key, 0)
        XCTAssertGreaterThan(params.h0, 0)
        XCTAssertThrowsError(try Cosmo.setValuesOf("no such set")) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try Cosmo.setKey(Cosmo.setCount() + 100))
    }

    func testSettings() throws {
        let settings = try Settings()
        try settings.set("parameters.h0", 68.0)
        XCTAssertEqual(try settings.get("parameters.h0"), 68.0)
        let before = try settings.fingerprint()
        try settings.setWithSd("parameters.h0", 69.0, 0.5)
        XCTAssertEqual(try settings.get("parameters.h0"), 69.0)
        XCTAssertNotEqual(try settings.fingerprint(), before)
        XCTAssertTrue(try settings.yaml().contains("h0"))
        try settings.validate()
        XCTAssertThrowsError(try settings.set("no.such.key", 1.0)) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .invalidInput)
        }
        XCTAssertGreaterThan(Settings.keyCount, 0)
        XCTAssertFalse(try Settings.keyInfo(0).key.isEmpty)
        XCTAssertGreaterThan(try settings.comovingDistance(0.5), 0)
        XCTAssertGreaterThan(try settings.cosmology().h0, 0)
    }

    func testTextFunctions() {
        XCTAssertFalse(Cosmo.version().isEmpty)
        XCTAssertFalse(Cosmo.errorKindName(1).isEmpty)
        XCTAssertEqual(Cosmo.errorKind(513), 1)
        XCTAssertFalse(Cosmo.statusName(0).isEmpty)
        XCTAssertFalse(Cosmo.noteText(1).isEmpty)
        XCTAssertTrue(CosmoNote(1).isNearLimit)
        XCTAssertTrue(CosmoNote(2 + 256 * 3).isUnavailable)
        XCTAssertEqual(CosmoNote(2 + 256 * 3).input, 2)
    }
}
