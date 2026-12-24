package cosmo_test

import (
	"fmt"

	cosmo "ricemath.com/cosmo"
)

// The plain call and the uncertain call side by side, as in docs/go.md.
func ExampleLuminosityDistanceU() {
	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	if err != nil {
		panic(err)
	}
	plain, err := cosmo.LuminosityDistance(&c, 1.0)
	if err != nil {
		panic(err)
	}
	z, err := cosmo.NewMeasured(1.0, 0.01)
	if err != nil {
		panic(err)
	}
	u, err := cosmo.LuminosityDistanceU(cosmo.ExactCosmology(c), z)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.6g Mpc\n", plain)
	fmt.Printf("uncertain: %.6g +- %.3g Mpc\n", u.Value, u.StdDev)
	fmt.Println(u.Value == plain)
	// Output:
	// plain: 6607.66 Mpc
	// uncertain: 6607.66 +- 81.7 Mpc
	// true
}
