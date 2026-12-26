using System.Globalization;
using RiceMath.Cosmo;

namespace RiceMath.Cosmo.Tests;

/// <summary>The halo and parameter set example of csharp/README.md.</summary>
internal static class HaloExample
{
    internal static string Run()
    {
        var p = CosmoParams.FlatLambda(70.0, 0.3);
        double r = Cosmology.HaloRadiusKpc(p, 0.0, 1.0e12, 200.0);
        double v = Cosmology.NfwCircularVelocityKmS(1.0e12, r, 10.0, 0.2);
        double c = Cosmology.HaloConcentration("duffy2008_200c_full_z0_2", 2.0e12, 0.0);
        var planck = CosmologySets.Params(CosmologySets.Key(0), false);
        string text = string.Create(CultureInfo.InvariantCulture, $"Halo radius: {r:F2} kpc\nCircular speed at 0.2 kpc: {v:F2} km/s\nConcentration: {c:F2}\nFirst set: {CosmologySets.Key(0)}, h0 {planck.H0:F2}\n");
        try
        {
            Cosmology.HaloRadiusKpc(p, 0.0, -1.0, 200.0);
        }
        catch (CosmoException e)
        {
            text += string.Create(CultureInfo.InvariantCulture, $"Error kind: {e.Kind}\n");
        }

        return text;
    }
}
