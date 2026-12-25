using System.Globalization;
using RiceMath.Cosmo;

namespace RiceMath.Cosmo.Tests;

/// <summary>The uncertain example of csharp/README.md.</summary>
internal static class UncertainExample
{
    internal static string Run()
    {
        var p = CosmoParams.FlatLambda(70.0, 0.3);
        double plain = Cosmology.ComovingDistance(p, 0.5);
        var model = MeasuredParams.Exact(p);
        MeasuredResult result = Cosmology.ComovingDistance(model, new Measured(0.5, 0.01));
        MeasuredResult warned = Cosmology.ComovingDistance(model, new Measured(0.01, 0.01));
        return string.Create(CultureInfo.InvariantCulture, $"{plain}\n{result}\n{warned}\n");
    }
}
