package main

import (
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

func main() {
	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	if err != nil {
		panic(err)
	}
	d, err := cosmo.LuminosityDistance(&c, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("luminosity distance at z = 1: %.6f Mpc\n", d)
}
