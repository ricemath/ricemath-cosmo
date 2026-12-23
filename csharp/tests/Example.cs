using System.Globalization;
using RiceMath.Cosmo;

namespace RiceMath.Cosmo.Tests;

/// <summary>The complete example of csharp/README.md.</summary>
internal static class Example
{
    internal static string Run()
    {
        var p = CosmoParams.FlatLambda(70.0, 0.3);
        double d = Cosmology.LuminosityDistance(p, 0.5);
        double age = Cosmology.Age(p, 0.0);
        string text = string.Create(CultureInfo.InvariantCulture, $"Luminosity distance at z=0.5: {d:F1} Mpc\nAge today: {age:F2} Gyr\n");
        try
        {
            Cosmology.EFunction(p, -1.0);
        }
        catch (CosmoException e)
        {
            text += string.Create(CultureInfo.InvariantCulture, $"Error kind: {e.Kind}, argument {e.Position}\n");
        }

        return text;
    }
}
