package cosmo_test

import (
	"errors"
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

func planck() cosmo.Cosmology[float64] {
	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
	if err != nil {
		panic(err)
	}
	return c
}

func ExampleFlat() {
	c := planck()
	fmt.Printf("H0 = %.10g\n", c.H0())
	fmt.Printf("Om0 = %.10g\n", c.Om0())
	fmt.Printf("Ode0 = %.10g\n", c.Ode0())
	fmt.Printf("Ogamma0 = %.10g\n", c.Ogamma0())
	fmt.Printf("Onu0 = %.10g\n", c.Onu0())
	fmt.Printf("Ok0 = %.10g\n", c.Ok0())
	fmt.Printf("flat = %v\n", c.IsFlat())
	// Output:
	// H0 = 70
	// Om0 = 0.3
	// Ode0 = 0.6999146809
	// Ogamma0 = 5.043185986e-05
	// Onu0 = 3.48871917e-05
	// Ok0 = 0
	// flat = true
}

func ExampleLuminosityDistance() {
	// docs:start
	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
	if err != nil {
		panic(err)
	}
	for _, z := range []float64{1, 1100} {
		d, err := cosmo.LuminosityDistance(&c, z)
		if err != nil {
			panic(err)
		}
		fmt.Printf("z = %g: luminosity distance = %.10g Mpc\n", z, d)
	}
	// docs:end

	// Output:
	// z = 1: luminosity distance = 6607.052377 Mpc
	// z = 1100: luminosity distance = 14993244.72 Mpc
}

func ExampleAge() {
	c := planck()
	for _, z := range []float64{0, 1} {
		t, err := cosmo.Age(&c, z)
		if err != nil {
			panic(err)
		}
		fmt.Printf("z = %g: age = %.10g Gyr\n", z, t)
	}
	// Output:
	// z = 0: age = 13.4616971 Gyr
	// z = 1: age = 5.746976515 Gyr
}

func ExampleRedshiftAtLuminosityDistance() {
	c := planck()
	z, err := cosmo.RedshiftAtLuminosityDistance(&c, 6607.657)
	if err != nil {
		panic(err)
	}
	fmt.Printf("redshift = %.6f\n", z)
	// Output:
	// redshift = 1.000074
}

func Example_errors() {
	// docs:start
	_, err := cosmo.Flat(-70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	var bad *cosmo.InvalidInputError
	fmt.Println(errors.Is(err, cosmo.ErrInvalidInput), errors.As(err, &bad))
	fmt.Printf("input %q: %s\n", bad.Name, bad.Reason)
	fmt.Println(err)

	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	if err != nil {
		fmt.Println(err)
	}
	_, err = cosmo.DistanceModulus(&c, 0)
	fmt.Println(errors.Is(err, cosmo.ErrNoValue), err)
	// docs:end

	// Output:
	// true true
	// input "h0": must be finite and greater than 0
	// invalid input h0: must be finite and greater than 0
	// true no value: the luminosity distance is not greater than 0
}
