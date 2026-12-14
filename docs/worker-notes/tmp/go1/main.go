package main

import (
	"errors"
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

func main() {
	c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	_, err := cosmo.DistanceModulus(&c, 0)
	var noValue *cosmo.NoValueError
	fmt.Println(errors.Is(err, cosmo.ErrNoValue), errors.As(err, &noValue))
	fmt.Println(err)
}
