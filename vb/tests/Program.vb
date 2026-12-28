Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Cosmo

' A plain test program: the exit code is not zero when a check fails.
' It calls the C# assembly from Visual Basic and replays the data of the C# tests.
Module Program
    Private failures As Integer
    Private ReadOnly Ci As CultureInfo = CultureInfo.InvariantCulture

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("numbers only: transfer_eh98", Sub() NumbersOnly(root))
        Run("Single: e_function and luminosity_distance", Sub() SingleForm(root))
        Run("structure: model", Sub() StructureForm(root))
        Run("measured number and array", Sub() MeasuredForms(root))
        Run("rejected input", AddressOf Rejected)
        Run("page names exist in the assembly", Sub() PageNames(root))
        Console.WriteLine(If(failures = 0, "Visual Basic tests passed", "Visual Basic tests failed: " & failures.ToString(Ci)))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL " & message)
        End If
    End Sub

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("done " & name)
        Catch e As Exception
            failures += 1
            Console.Error.WriteLine("FAIL " & name & ": " & e.ToString())
        End Try
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_cosmo.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "-" : Return 0.0
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case "nan" : Return Double.NaN
            Case Else : Return Double.Parse(s, Ci)
        End Select
    End Function

    Private Function Pascal(snake As String) As String
        Return String.Concat(snake.Split("_"c).Select(Function(w) Char.ToUpperInvariant(w(0)) & w.Substring(1)))
    End Function

    ' Rows of a tab file: the lines that are not comments, split at tabs.
    Private Function Rows(path As String) As List(Of String())
        Return File.ReadAllLines(path).Where(Function(l) l.Length > 0 AndAlso l(0) <> "#"c).Select(Function(l) l.Split(vbTab(0))).ToList()
    End Function

    Private Function Pick(row As String(), head As String(), name As String) As String
        Return row(Array.IndexOf(head, name))
    End Function

    Private Function ModelKind(s As String) As CosmologyKind
        Return If(s = "flat", CosmologyKind.Flat, CosmologyKind.Curved)
    End Function

    Private Function ModelDe(s As String) As DarkEnergyModel
        Select Case s
            Case "lambda" : Return DarkEnergyModel.Lambda
            Case "w" : Return DarkEnergyModel.ConstantW
            Case Else : Return DarkEnergyModel.W0Wa
        End Select
    End Function

    Private Function ParamsOf(row As String(), head As String()) As CosmoParams
        Dim v = {"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"}.Select(Function(k) Num(Pick(row, head, k))).ToArray()
        Return New CosmoParams(v(0), v(1), v(2), v(3), v(4), v(5), v(6), ModelKind(Pick(row, head, "kind")), ModelDe(Pick(row, head, "de")))
    End Function

    Private Function ParamsF32Of(row As String(), head As String()) As CosmoParamsF32
        Dim v = {"h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"}.Select(Function(k) CSng(Num(Pick(row, head, k)))).ToArray()
        Return New CosmoParamsF32(v(0), v(1), v(2), v(3), v(4), v(5), v(6), ModelKind(Pick(row, head, "kind")), ModelDe(Pick(row, head, "de")))
    End Function

    ' Form: numbers only. The tolerance is the column rel of the file.
    Private Sub NumbersOnly(root As String)
        Dim count As Integer = 0
        For Each c In Rows(Path.Combine(root, "tests", "data", "transfer_eh98.tsv"))
            If c(0) = "function" Then Continue For
            Dim v = c.Skip(1).Take(6).Select(AddressOf Num).ToArray()
            Dim got As Double = If(c(0) = "transfer_eh98",
                Cosmology.TransferEh98(v(5), v(0), v(1), v(2), v(3)),
                Cosmology.TransferEh98Nowiggle(v(5), v(0), v(1), v(2), v(3)))
            Dim want As Double = Num(c(7))
            Check(Math.Abs(got - want) <= Num(c(8)) * Math.Abs(want), c(0) & ": got " & got.ToString("R", Ci) & ", want " & want.ToString("R", Ci))
            count += 1
        Next
        Check(count >= 2, "transfer rows: " & count.ToString(Ci))
    End Sub

    ' Form: Single. Replays rows of values_f32.tsv with the bound k * eps * scale of the C# test.
    Private Sub SingleForm(root As String)
        Dim fx = Path.Combine(root, "tests", "fixtures")
        Dim mrows = Rows(Path.Combine(fx, "models_f32.tsv"))
        Dim mhead = mrows(0)
        Dim models = mrows.Skip(1).Where(Function(r) Pick(r, mhead, "error") = "-").ToDictionary(Function(r) r(0), Function(r) ParamsF32Of(r, mhead))
        Dim vrows = Rows(Path.Combine(fx, "values_f32.tsv"))
        Dim vhead = vrows(0)
        Dim eps As Double = Math.Pow(2.0, -23)
        Dim count As Integer = 0
        For Each r In vrows.Skip(1)
            Dim fn = Pick(r, vhead, "function")
            If (fn <> "e_function" AndAlso fn <> "luminosity_distance") OrElse Not models.ContainsKey(Pick(r, vhead, "model")) Then Continue For
            Dim o = Pick(r, vhead, "o")
            If o = "-" Then Continue For
            Dim z As Single = CSng(Num(Pick(r, vhead, "z")))
            Dim p = models(Pick(r, vhead, "model"))
            Dim got As Double = If(fn = "e_function", Cosmology.EFunction(p, z), Cosmology.LuminosityDistance(p, z))
            Dim bound As Double = Num(Pick(r, vhead, "k")) * eps * Num(Pick(r, vhead, "scale"))
            Check(Math.Abs(got - Num(o)) <= bound, "f32 " & fn & " " & Pick(r, vhead, "model") & " z=" & z.ToString("R", Ci))
            count += 1
        Next
        Check(count > 20, "f32 rows: " & count.ToString(Ci))
    End Sub

    ' Form: structure. The fields of the model are compared with models.tsv.
    Private Sub StructureForm(root As String)
        Dim mrows = Rows(Path.Combine(root, "tests", "fixtures", "models.tsv"))
        Dim head = mrows(0)
        Dim eps As Double = Math.Pow(2.0, -52)
        Dim count As Integer = 0
        For Each r In mrows.Skip(1)
            If Pick(r, head, "error") <> "-" Then Continue For
            Dim m As ModelValues = Cosmology.Model(ParamsOf(r, head))
            Dim k As Double = Num(Pick(r, head, "k"))
            Dim og As Double = Num(Pick(r, head, "ogamma0"))
            Dim onu As Double = Num(Pick(r, head, "onu0"))
            Check(Math.Abs(m.Ogamma0 - og) <= k * eps * og, Pick(r, head, "id") & ": ogamma0")
            Check(Math.Abs(m.Onu0 - onu) <= k * eps * onu, Pick(r, head, "id") & ": onu0")
            Check(m.H0 = Num(Pick(r, head, "h0")), Pick(r, head, "id") & ": h0")
            count += 1
        Next
        Check(count > 10, "model rows: " & count.ToString(Ci))
    End Sub

    Private Function Close(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Max(Math.Abs(b), 1.0E-300) + 1.0E-300
    End Function

    ' Forms: measured number and array. Rows of uncertain_reference.tsv, relative tolerance 1e-9.
    Private Sub MeasuredForms(root As String)
        Dim count As Integer = 0
        For Each c In Rows(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If c.Length < 28 OrElse c(2) <> "comoving_distance" Then Continue For
            Dim v = c.Skip(3).Take(8).Select(AddressOf Num).ToArray()
            Dim s = c.Skip(11).Take(8).Select(AddressOf Num).ToArray()
            Dim g = c.Skip(19).Take(8).Select(AddressOf Num).ToArray()
            Dim want As Double = Num(c(27))
            Dim kind = If(c(0) = "1", CosmologyKind.Flat, CosmologyKind.Curved)
            Dim de As DarkEnergyModel = If(c(1) = "lambda", DarkEnergyModel.Lambda, If(c(1) = "cpl", DarkEnergyModel.W0Wa, DarkEnergyModel.ConstantW))
            Dim np As New CosmoParams(v(0), v(1), v(2), v(3), v(4), v(5), v(6), kind, de)
            Dim mp As New MeasuredParams(New Measured(v(0), s(0)), New Measured(v(1), s(1)), New Measured(v(2), s(2)), New Measured(v(3), s(3)),
                                         New Measured(v(4), s(4)), New Measured(v(5), s(5)), New Measured(v(6), s(6)), kind, de)
            Dim plain As Double = Cosmology.ComovingDistance(np, v(7))
            Dim a As MeasuredResult = Cosmology.ComovingDistance(mp, New Measured(v(7), s(7)))
            Check(a.Value = plain, "measured value has the bits of the plain call")
            Check(Close(a.StdDev, want), "measured std_dev " & a.StdDev.ToString("R", Ci) & " vs " & want.ToString("R", Ci))
            Dim b As MeasuredResult = CosmologyUncertain.ComovingDistancePropagate(np, v, s, Nothing)
            Check(b.Value = plain, "array value has the bits of the plain call")
            Check(Close(b.StdDev, want), "array std_dev " & b.StdDev.ToString("R", Ci) & " vs " & want.ToString("R", Ci))
            For i As Integer = 0 To a.Gradient.Count - 1
                Check(Close(a.Gradient(i), g(i)), "gradient " & i.ToString(Ci))
            Next
            count += 1
        Next
        Check(count >= 2, "uncertain rows: " & count.ToString(Ci))
    End Sub

    ' A rejected input throws CosmoException with the kind and the field.
    Private Sub Rejected()
        Dim p = CosmoParams.FlatLambda(70.0, 0.3)
        Dim caught As CosmoException = Nothing
        Try
            Cosmology.EFunction(p, -1.0)
        Catch e As CosmoException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no CosmoException was thrown")
        If caught IsNot Nothing Then
            Check(caught.Kind = CosmoErrorKind.InvalidInput, "kind: " & caught.Kind.ToString())
            Check(caught.Field.Length > 0, "the field is empty")
            Check(caught.Position.HasValue AndAlso caught.Position.Value = 1, "position")
            Console.WriteLine("error: " & caught.Message)
        End If
        Check(Cosmology.EFunction(p, 0.0) = 1.0, "E(0) is 1 after an error")
    End Sub

    ' Each function name in the table of vb/README.md exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim begin As Integer = page.IndexOf("<!-- functions:begin -->", StringComparison.Ordinal)
        Dim [end] As Integer = page.IndexOf("<!-- functions:end -->", StringComparison.Ordinal)
        Check(begin >= 0 AndAlso [end] > begin, "the page has no function table")
        If begin < 0 OrElse [end] < begin Then Return
        Dim known As New HashSet(Of String)
        For Each t In {GetType(Cosmology), GetType(CosmologyUncertain)}
            For Each m In t.GetMethods(BindingFlags.Public Or BindingFlags.Static)
                known.Add(m.Name)
            Next
        Next
        Dim count As Integer = 0
        For Each line In page.Substring(begin, [end] - begin).Split(vbLf(0))
            Dim m As Match = Regex.Match(line, "^\| `([A-Za-z0-9]+)` \|")
            If m.Success Then
                Check(known.Contains(m.Groups(1).Value), "the assembly has no function " & m.Groups(1).Value)
                count += 1
            End If
        Next
        Check(count > 50, "table lines: " & count.ToString(Ci))
    End Sub
End Module
