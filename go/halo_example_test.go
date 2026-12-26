package cosmo_test

import (
	"fmt"

	cosmo "ricemath.com/cosmo"
)

func Example_halos() {
	set, err := cosmo.LookupCosmologySet("planck2018_ttteee_lowe_lensing")
	if err != nil {
		panic(err)
	}
	c, err := cosmo.CosmologyFromSet(set, nil)
	if err != nil {
		panic(err)
	}
	r, _ := cosmo.HaloRadiusKpc(&c, 0.0, 1e12, 200.0)
	v, _ := cosmo.NfwCircularVelocityKmS(1e12, r, 8.0, r)
	s, _ := cosmo.ProperKpcPerArcsec(&c, 1.0)
	fmt.Printf("radius = %.6g kpc\n", r)
	fmt.Printf("speed at the radius = %.6g km/s\n", v)
	fmt.Printf("scale = %.6g kpc per arcsec\n", s)
	// Output:
	// radius = 211.634 kpc
	// speed at the radius = 142.557 km/s
	// scale = 8.24836 kpc per arcsec
}
