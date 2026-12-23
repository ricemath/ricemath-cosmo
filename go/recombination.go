package cosmo

// The recombination and baryon-drag redshift fits, as src/recombination.rs.

func checkDensities[T Float](wb, wm T, matterMax float64) error {
	if !isFinite(wb) || wb < fromF64[T](0.0025) || wb > fromF64[T](0.25) {
		return &InvalidInputError{Name: "baryon_h2", Reason: "must be finite and in [0.0025, 0.25]"}
	}
	if !isFinite(wm) || wm < fromF64[T](0.025) || wm > fromF64[T](matterMax) {
		return &InvalidInputError{Name: "matter_h2", Reason: "must be finite and within the fit's documented matter range"}
	}
	if wb > wm {
		return &InvalidInputError{Name: "baryon_h2", Reason: "baryon density must not exceed total matter density"}
	}
	return nil
}

// RecombinationRedshiftHS96 returns the last-scattering redshift of the Hu and Sugiyama fit
// for the physical densities baryonH2 and matterH2 (dimensionless). InvalidInputError names
// baryon_h2 or matter_h2 for a value out of range, or baryon_h2 above total matter.
func RecombinationRedshiftHS96[T Float](baryonH2, matterH2 T) (T, error) {
	if err := checkDensities(baryonH2, matterH2, 0.64); err != nil {
		return 0, err
	}
	f := fromF64[T]
	g1 := f(0.0783) * powf(baryonH2, f(-0.238)) / (1 + T(f(39.5)*powf(baryonH2, f(0.763))))
	g2 := f(0.560) / (1 + T(f(21.1)*powf(baryonH2, f(1.81))))
	return value(f(1048) * (1 + T(f(0.00124)*powf(baryonH2, f(-0.738)))) * (1 + T(g1*powf(matterH2, g2))))
}

// DragRedshiftEH98 returns the baryon-drag redshift of Eisenstein and Hu (1998), equation 4.
// Errors are those of RecombinationRedshiftHS96, with the matter range up to 0.25.
func DragRedshiftEH98[T Float](baryonH2, matterH2 T) (T, error) {
	if err := checkDensities(baryonH2, matterH2, 0.25); err != nil {
		return 0, err
	}
	f := fromF64[T]
	b1 := f(0.313) * powf(matterH2, f(-0.419)) * (1 + T(f(0.607)*powf(matterH2, f(0.674))))
	b2 := f(0.238) * powf(matterH2, f(0.223))
	return value(f(1291) * powf(matterH2, f(0.251)) / (1 + T(f(0.659)*powf(matterH2, f(0.828)))) * (1 + T(b1*powf(baryonH2, b2))))
}
