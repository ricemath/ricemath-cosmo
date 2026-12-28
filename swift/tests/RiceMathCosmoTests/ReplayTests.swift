import Foundation
import XCTest

@testable import RiceMathCosmo

typealias Call64 = @Sendable (Params, [Double]) throws -> Double
typealias Call32 = @Sendable (ParamsF32, [Float]) throws -> Float

let calls64: [String: Call64] = [
    "age": { try Cosmo.age($0, $1[0]) },
    "angular_diameter_distance": { try Cosmo.angularDiameterDistance($0, $1[0]) },
    "angular_diameter_distance_between": { try Cosmo.angularDiameterDistanceBetween($0, $1[0], $1[1]) },
    "comoving_distance": { try Cosmo.comovingDistance($0, $1[0]) },
    "comoving_distance_between": { try Cosmo.comovingDistanceBetween($0, $1[0], $1[1]) },
    "comoving_kpc_per_arcmin": { try Cosmo.comovingKpcPerArcmin($0, $1[0]) },
    "comoving_volume": { try Cosmo.comovingVolume($0, $1[0]) },
    "critical_density": { try Cosmo.criticalDensity($0, $1[0]) },
    "dark_energy_density_scale": { try Cosmo.darkEnergyDensityScale($0, $1[0]) },
    "dark_energy_w": { try Cosmo.darkEnergyW($0, $1[0]) },
    "differential_comoving_volume": { try Cosmo.differentialComovingVolume($0, $1[0]) },
    "distance_modulus": { try Cosmo.distanceModulus($0, $1[0]) },
    "e_function": { try Cosmo.eFunction($0, $1[0]) },
    "hubble_distance": { p, _ in try Cosmo.hubbleDistance(p) },
    "hubble_parameter": { try Cosmo.hubbleParameter($0, $1[0]) },
    "hubble_time": { p, _ in try Cosmo.hubbleTime(p) },
    "inv_e_function": { try Cosmo.invEFunction($0, $1[0]) },
    "lookback_time": { try Cosmo.lookbackTime($0, $1[0]) },
    "luminosity_distance": { try Cosmo.luminosityDistance($0, $1[0]) },
    "omega_curvature": { try Cosmo.omegaCurvature($0, $1[0]) },
    "omega_dark_energy": { try Cosmo.omegaDarkEnergy($0, $1[0]) },
    "omega_matter": { try Cosmo.omegaMatter($0, $1[0]) },
    "omega_neutrino": { try Cosmo.omegaNeutrino($0, $1[0]) },
    "omega_photon": { try Cosmo.omegaPhoton($0, $1[0]) },
    "proper_kpc_per_arcmin": { try Cosmo.properKpcPerArcmin($0, $1[0]) },
    "transverse_comoving_distance": { try Cosmo.transverseComovingDistance($0, $1[0]) },
    "redshift_at_age": { try Cosmo.redshiftAtAge($0, $1[0]) },
    "redshift_at_comoving_distance": { try Cosmo.redshiftAtComovingDistance($0, $1[0]) },
    "redshift_at_distance_modulus": { try Cosmo.redshiftAtDistanceModulus($0, $1[0]) },
    "redshift_at_lookback_time": { try Cosmo.redshiftAtLookbackTime($0, $1[0]) },
    "redshift_at_luminosity_distance": { try Cosmo.redshiftAtLuminosityDistance($0, $1[0]) },
]

let calls32: [String: Call32] = [
    "age": { try Cosmo.age($0, $1[0]) },
    "angular_diameter_distance": { try Cosmo.angularDiameterDistance($0, $1[0]) },
    "angular_diameter_distance_between": { try Cosmo.angularDiameterDistanceBetween($0, $1[0], $1[1]) },
    "comoving_distance": { try Cosmo.comovingDistance($0, $1[0]) },
    "comoving_distance_between": { try Cosmo.comovingDistanceBetween($0, $1[0], $1[1]) },
    "comoving_kpc_per_arcmin": { try Cosmo.comovingKpcPerArcmin($0, $1[0]) },
    "comoving_volume": { try Cosmo.comovingVolume($0, $1[0]) },
    "critical_density": { try Cosmo.criticalDensity($0, $1[0]) },
    "dark_energy_density_scale": { try Cosmo.darkEnergyDensityScale($0, $1[0]) },
    "dark_energy_w": { try Cosmo.darkEnergyW($0, $1[0]) },
    "differential_comoving_volume": { try Cosmo.differentialComovingVolume($0, $1[0]) },
    "distance_modulus": { try Cosmo.distanceModulus($0, $1[0]) },
    "e_function": { try Cosmo.eFunction($0, $1[0]) },
    "hubble_distance": { p, _ in try Cosmo.hubbleDistance(p) },
    "hubble_parameter": { try Cosmo.hubbleParameter($0, $1[0]) },
    "hubble_time": { p, _ in try Cosmo.hubbleTime(p) },
    "inv_e_function": { try Cosmo.invEFunction($0, $1[0]) },
    "lookback_time": { try Cosmo.lookbackTime($0, $1[0]) },
    "luminosity_distance": { try Cosmo.luminosityDistance($0, $1[0]) },
    "omega_curvature": { try Cosmo.omegaCurvature($0, $1[0]) },
    "omega_dark_energy": { try Cosmo.omegaDarkEnergy($0, $1[0]) },
    "omega_matter": { try Cosmo.omegaMatter($0, $1[0]) },
    "omega_neutrino": { try Cosmo.omegaNeutrino($0, $1[0]) },
    "omega_photon": { try Cosmo.omegaPhoton($0, $1[0]) },
    "proper_kpc_per_arcmin": { try Cosmo.properKpcPerArcmin($0, $1[0]) },
    "transverse_comoving_distance": { try Cosmo.transverseComovingDistance($0, $1[0]) },
    "redshift_at_age": { try Cosmo.redshiftAtAge($0, $1[0]) },
    "redshift_at_comoving_distance": { try Cosmo.redshiftAtComovingDistance($0, $1[0]) },
    "redshift_at_distance_modulus": { try Cosmo.redshiftAtDistanceModulus($0, $1[0]) },
    "redshift_at_lookback_time": { try Cosmo.redshiftAtLookbackTime($0, $1[0]) },
    "redshift_at_luminosity_distance": { try Cosmo.redshiftAtLuminosityDistance($0, $1[0]) },
]

/// Replays the oracle data that the Java tests replay, with the tolerances of the Java tests.
final class ReplayTests: XCTestCase {
    private func modelKind(_ r: [String]) -> (kind: Int32, darkEnergy: Int32) {
        (r[1] == "flat" ? 0 : 1, r[7] == "lambda" ? 0 : (r[7] == "w" ? 1 : 2))
    }

    /// Replays one precision. Returns the function names that had rows.
    private func replay(single: Bool) throws -> (rows: Int, names: Set<String>) {
        let suffix = single ? "_f32" : ""
        let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
        var models64: [String: Params] = [:]
        var models32: [String: ParamsF32] = [:]
        var count = 0
        var names = Set<String>()
        for r in try tableRows("models\(suffix).tsv") {
            let (kind, de) = modelKind(r)
            let v = try [2, 3, 4, 5, 6, 8, 9].map { try real(r[$0]) }
            let expectedError = r[17]
            do {
                let oracle = try (10...13).map { try real(r[$0]) }
                let got: [Double]
                if single {
                    let p = ParamsF32(h0: Float(v[0]), om0: Float(v[1]), ode0: Float(v[2]),
                                      tCmb0: Float(v[3]), nEff: Float(v[4]), w0: Float(v[5]),
                                      wa: Float(v[6]), kind: kind, darkEnergy: de)
                    let m = try Cosmo.model(p)
                    got = [m.ogamma0, m.onu0, m.ode0, m.ok0].map(Double.init)
                    XCTAssertEqual(m.flat, kind == 0, r[0])
                    XCTAssertEqual(m.h0, Float(v[0]), r[0])
                    XCTAssertEqual(m.om0, Float(v[1]), r[0])
                    models32[r[0]] = p
                } else {
                    let p = Params(h0: v[0], om0: v[1], ode0: v[2], tCmb0: v[3], nEff: v[4],
                                   w0: v[5], wa: v[6], kind: kind, darkEnergy: de)
                    let m = try Cosmo.model(p)
                    got = [m.ogamma0, m.onu0, m.ode0, m.ok0]
                    XCTAssertEqual(m.flat, kind == 0, r[0])
                    XCTAssertEqual(m.h0, v[0], r[0])
                    XCTAssertEqual(m.om0, v[1], r[0])
                    models64[r[0]] = p
                }
                XCTAssertEqual(expectedError, "-", "A bad model was accepted: \(r[0])")
                let k = try real(r[14])
                for i in 0..<4 {
                    let scale = i < 2 ? oracle[i] : 1 + v[1] + got[0] + got[1] + (i == 3 ? got[2] : 0)
                    assertClose(got[i], oracle[i], k * eps * scale, r[0])
                }
            } catch let error as CosmoError {
                XCTAssertNotEqual(expectedError, "-", "\(r[0]) \(error)")
                XCTAssertEqual(error.kind, .invalidInput, r[0])
                XCTAssertEqual(error.field, expectedError, r[0])
                XCTAssertFalse(error.reason.isEmpty, r[0])
            }
        }
        for file in ["values", "inverse"] {
            let inverse = file == "inverse"
            for r in try tableRows("\(file)\(suffix).tsv") {
                let oracleText = r[inverse ? 3 : 4]
                let scale = try real(r[inverse ? 5 : 6])
                let bound = try real(r[inverse ? 6 : 7]) * eps * scale
                var inputs: [Double] = []
                if inverse || r[2] != "-" { inputs.append(try real(r[2])) }
                if !inverse && r[3] != "-" { inputs.append(try real(r[3])) }
                let name = r[0]
                do {
                    let value: Double
                    if single {
                        let model = try XCTUnwrap(models32[r[1]], "no model \(r[1])")
                        let call = try XCTUnwrap(calls32[name], "no Swift call for \(name)")
                        value = Double(try call(model, inputs.map { Float($0) }))
                    } else {
                        let model = try XCTUnwrap(models64[r[1]], "no model \(r[1])")
                        let call = try XCTUnwrap(calls64[name], "no Swift call for \(name)")
                        value = try call(model, inputs)
                    }
                    XCTAssertNotEqual(oracleText, "-", "NoValue expected: \(name) \(r[1])")
                    let oracle = try real(oracleText)
                    assertClose(value, oracle, bound, "\(file)\(suffix) \(name) \(r[1])")
                    if !inverse && r[8] != "-" {
                        let twin = try real(r[8])
                        assertClose(value, twin, bound + abs(twin - oracle), "twin \(name)")
                    }
                } catch let error as CosmoError {
                    XCTAssertEqual(oracleText, "-", "Unexpected error \(name) \(r[1]) \(error)")
                    XCTAssertEqual(error.kind, .noValue, "\(name) \(r[1])")
                }
                names.insert(name)
                count += 1
            }
        }
        return (count, names)
    }

    func testReplayDouble() throws {
        let (rows, names) = try replay(single: false)
        XCTAssertGreaterThan(rows, 1000)
        XCTAssertEqual(names, Set(calls64.keys), "each call of the table has rows")
    }

    func testReplayFloat() throws {
        let (rows, names) = try replay(single: true)
        XCTAssertGreaterThan(rows, 1000)
        XCTAssertEqual(names, Set(calls32.keys), "each call of the table has rows")
    }

    /// A function with no replay data is named here with the reason. It is not a failure.
    func testFunctionsWithNoReplayData() throws {
        let replayed = Set(calls64.keys.map { "rm_cosmo_" + $0 })
        let plain = try headerFunctionNames().filter { name in
            !["_f32", "_u", "_propagate", "_f32_u", "_propagate_f32"].contains { name.hasSuffix($0) }
        }
        XCTAssertFalse(plain.isEmpty, "the headers have no function")
        for name in plain where !replayed.contains(name) {
            print("no replay data: \(name): the oracle tables have no rows for it; "
                + "the behavior, native reference and uncertain tests call it")
        }
    }
}

/// Compares the functions without oracle tables to direct C calls, bit for bit.
final class NativeReferenceTests: XCTestCase {
    func testBitsEqualTheDirectCCalls() throws {
        let path = try XCTUnwrap(
            ProcessInfo.processInfo.environment["RICEMATH_SWIFT_REFERENCE"],
            "RICEMATH_SWIFT_REFERENCE is not set")
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var count = 0
        for row in text.split(separator: "\n") {
            let f = row.split(separator: "\t").map(String.init)
            XCTAssertEqual(f.count, 3, "\(row)")
            let expected = try XCTUnwrap(Double(f[2]), "hex float \(f[2])")
            let radiation = f[0].hasSuffix("horizon")
            let single = f[1] == "f32"
            let inputs: [Double] = switch f[0] {
            case "sound_horizon": [0.05, 1100]
            case "particle_horizon": [1100]
            case "comoving_volume_between": [0.5, 2]
            default: [1]
            }
            let value: Double
            if single {
                let p = radiation
                    ? ParamsF32(h0: 67.5, om0: 0.31, tCmb0: 2.725, nEff: 3.046)
                    : ParamsF32.flat(h0: 70, om0: 0.3)
                let x = inputs.map { Float($0) }
                value = Double(try nativeSingle(f[0], p, x))
            } else {
                let p = radiation
                    ? Params(h0: 67.5, om0: 0.31, tCmb0: 2.725, nEff: 3.046)
                    : Params.flat(h0: 70, om0: 0.3)
                value = try nativeDouble(f[0], p, inputs)
            }
            XCTAssertEqual(value.bitPattern, expected.bitPattern, "\(row) Swift=\(value)")
            count += 1
        }
        XCTAssertEqual(count, 10, "the direct C reference is incomplete")
    }

    private func nativeDouble(_ name: String, _ p: Params, _ x: [Double]) throws -> Double {
        switch name {
        case "growth_factor": return try Cosmo.growthFactor(p, x[0])
        case "growth_rate": return try Cosmo.growthRate(p, x[0])
        case "comoving_volume_between": return try Cosmo.comovingVolumeBetween(p, x[0], x[1])
        case "particle_horizon": return try Cosmo.particleHorizon(p, x[0])
        case "sound_horizon": return try Cosmo.soundHorizon(p, x[0], x[1])
        default: throw UnknownReferenceName(name)
        }
    }

    private func nativeSingle(_ name: String, _ p: ParamsF32, _ x: [Float]) throws -> Float {
        switch name {
        case "growth_factor": return try Cosmo.growthFactor(p, x[0])
        case "growth_rate": return try Cosmo.growthRate(p, x[0])
        case "comoving_volume_between": return try Cosmo.comovingVolumeBetween(p, x[0], x[1])
        case "particle_horizon": return try Cosmo.particleHorizon(p, x[0])
        case "sound_horizon": return try Cosmo.soundHorizon(p, x[0], x[1])
        default: throw UnknownReferenceName(name)
        }
    }
}

struct UnknownReferenceName: Error { let name: String; init(_ name: String) { self.name = name } }
