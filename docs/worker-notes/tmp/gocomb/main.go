package main

import (
	"errors"
	"fmt"

	cosmo "github.com/ricemath/ricemath-cosmo-rust/go"
)

var _ = errors.Is

func main() {
	c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	c32, _ := cosmo.Flat[float32](70, 0.3, cosmo.Lambda[float32](), cosmo.NoRadiation[float32]())
	{
		fmt.Println("@@2")
		c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
		fmt.Println(c.H0(), c.Om0(), c.Ode0(), c.IsFlat(), err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@3")
		c, err := cosmo.NewCosmology(70.0, 0.3, 0.6, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
		fmt.Printf("%.2f %v %v\n", c.Ok0(), c.IsFlat(), err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@4")
		r := cosmo.NewRadiation(2.725, 3.046)
		fmt.Println(r.TCMB0, r.NEff)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@5")
		de := cosmo.ConstantW(-0.9)
		fmt.Println(de.Kind, de.W)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@6")
		v, err := cosmo.CriticalDensity(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@7")
		v, err := cosmo.DarkEnergyDensityScale(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@8")
		v, err := cosmo.DarkEnergyW(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@9")
		v, err := cosmo.OmegaCurvature(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@10")
		v, err := cosmo.OmegaDarkEnergy(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@11")
		v, err := cosmo.OmegaMatter(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@12")
		v, err := cosmo.OmegaNeutrino(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@13")
		v, err := cosmo.OmegaPhoton(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@14")
		v, err := cosmo.AngularDiameterDistance(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@15")
		v, err := cosmo.ComovingDistance(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@16")
		v, err := cosmo.LuminosityDistance(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@17")
		v, err := cosmo.EFunction(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@18")
		v, err := cosmo.HubbleParameter(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@19")
		v, err := cosmo.InvEFunction(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@20")
		v, err := cosmo.RedshiftAtComovingDistance(&c, 3000)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@21")
		v, err := cosmo.RedshiftAtDistanceModulus(&c, 44)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@22")
		v, err := cosmo.RedshiftAtLuminosityDistance(&c, 6000)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@23")
		v, err := cosmo.RedshiftAtAge(&c, 5)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@24")
		v, err := cosmo.RedshiftAtLookbackTime(&c, 5)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@25")
		v, err := cosmo.ComovingKpcPerArcmin(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@26")
		v, err := cosmo.DistanceModulus(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@27")
		v, err := cosmo.ProperKpcPerArcmin(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@28")
		v, err := cosmo.Age(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@29")
		v := cosmo.HubbleTime(&c)
		fmt.Printf("%.6f\n", v)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@30")
		v, err := cosmo.LookbackTime(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@31")
		v, err := cosmo.AngularDiameterDistanceBetween(&c, 1, 2)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@32")
		v, err := cosmo.ComovingDistanceBetween(&c, 1, 2)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@33")
		v := cosmo.HubbleDistance(&c)
		fmt.Printf("%.6f\n", v)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@34")
		v, err := cosmo.TransverseComovingDistance(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@35")
		v, err := cosmo.ComovingVolume(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@36")
		v, err := cosmo.DifferentialComovingVolume(&c, 1)
		fmt.Printf("%.6f %v\n", v, err)
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@37")
		_, err := cosmo.Flat(-70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
		var bad *cosmo.InvalidInputError
		if errors.As(err, &bad) {
			fmt.Printf("input %q: %s\n", bad.Name, bad.Reason)
		}
		_ = c
		_ = c32
	}
	{
		fmt.Println("@@38")
		c32, _ := cosmo.Flat[float32](70, 0.3, cosmo.Lambda[float32](), cosmo.NoRadiation[float32]())
		a, err := cosmo.Age(&c32, 1)
		fmt.Printf("%.4f Gyr %v\n", a, err)
		_ = c
		_ = c32
	}
}
