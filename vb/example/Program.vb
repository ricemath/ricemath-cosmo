Imports System
Imports System.Globalization
Imports RiceMath.Cosmo

Module Example
    Sub Main()
        Dim ci = CultureInfo.InvariantCulture
        Dim p = CosmoParams.FlatLambda(70.0, 0.3)
        Dim d As Double = Cosmology.LuminosityDistance(p, 0.5)
        Dim age As Double = Cosmology.Age(p, 0.0)
        Console.WriteLine(String.Format(ci, "Luminosity distance at z=0.5: {0:F1} Mpc", d))
        Console.WriteLine(String.Format(ci, "Age today: {0:F2} Gyr", age))
        Dim model = MeasuredParams.Exact(p)
        Dim r As MeasuredResult = Cosmology.ComovingDistance(model, New Measured(0.5, 0.01))
        Console.WriteLine(String.Format(ci, "Comoving distance: {0:F1} +/- {1:F1} Mpc", r.Value, r.StdDev))
        Try
            Cosmology.EFunction(p, -1.0)
        Catch e As CosmoException
            Console.WriteLine(String.Format(ci, "Error kind: {0}, argument {1}", e.Kind, e.Position))
        End Try
    End Sub
End Module
