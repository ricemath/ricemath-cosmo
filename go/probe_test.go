package cosmo

import ("testing";"fmt")

func TestProbe(t *testing.T) {
	c, _ := Flat(70.0, 0.3, Lambda[float64](), NewRadiation(2.725, 3.04))
	o, _ := NewCosmology(70.0, 0.3, 0.0, Lambda[float64](), NoRadiation[float64]())
	for _, z := range []float64{1e10, 1e100, 1e300, 1.7e308} {
		a, e1 := ComovingDistance(&c, z)
		b, e2 := Age(&c, z)
		d, e3 := ComovingDistance(&o, z)
		fmt.Println(z, a, e1, b, e2, d, e3)
	}
	for _, v := range []float64{1e300, 1e-300, 1e10} {
		_, e := RedshiftAtComovingDistance(&c, v)
		_, e2 := RedshiftAtAge(&c, v)
		fmt.Println(v, e, e2)
	}
}
