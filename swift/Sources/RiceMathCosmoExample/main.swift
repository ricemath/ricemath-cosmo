import RiceMathCosmo

func show(_ label: String, _ value: Double, _ unit: String) {
    let rounded = (value * 100).rounded() / 100
    print("\(label) = \(rounded) \(unit)")
}

let model = Params.flat(h0: 70.0, om0: 0.3)

do {
    show("H(0)", try Cosmo.hubbleParameter(model, 0.0), "km/s/Mpc")
    show("Comoving distance at z = 1", try Cosmo.comovingDistance(model, 1.0), "Mpc")
    show("Age at z = 0", try Cosmo.age(model, 0.0), "Gyr")
} catch {
    print("Unexpected error: \(error)")
}

do {
    _ = try Cosmo.comovingDistance(model, -1.0)
} catch let error as CosmoError {
    print("Error: \(error.kind.map { "\($0)" } ?? "unknown") field=\(error.field)")
} catch {
    print("Unexpected error: \(error)")
}

do {
    let measured = ParamsU(h0: Measured(70.0, stdDev: 1.0), om0: Measured(0.3, stdDev: 0.01))
    let result = try Cosmo.comovingDistance(measured, Measured(0.5, stdDev: 0.02))
    print("Comoving distance at z = 0.5: \((result.value * 10).rounded() / 10) Mpc,")
    print("standard deviation \((result.stdDev * 10).rounded() / 10) Mpc, no note: \(result.note.isNone)")
} catch {
    print("Unexpected error: \(error)")
}
