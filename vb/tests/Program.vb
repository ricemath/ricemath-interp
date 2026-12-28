Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Interp

' Plain test program for the Visual Basic calls of RiceMath.Interp.
' Usage: Tests FIXTURE_DIR PAGE. The exit code is not zero when a check fails.
Module Program
    Private checks As Integer
    Private failures As Integer

    Private Sub Ok(condition As Boolean, message As String)
        checks += 1
        If Not condition Then
            failures += 1
            If failures <= 50 Then Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Private Function Parse(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function List(s As String) As Double()
        If s = "-" Then Return New Double() {}
        Return s.Split(","c).Select(Function(v) Parse(v)).ToArray()
    End Function

    Private Function ToF(a As Double()) As Single()
        Return a.Select(Function(v) CSng(v)).ToArray()
    End Function

    ' Reads a table of the fixture folder: one dictionary for each row.
    Private Function Read(tsvPath As String) As List(Of Dictionary(Of String, String))
        Dim rows As New List(Of Dictionary(Of String, String))
        Dim header As String() = Nothing
        For Each line As String In File.ReadAllLines(tsvPath)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Trim().Length = 0 Then Continue For
            Dim cells As String() = line.Split(vbTab(0))
            If header Is Nothing Then
                header = cells
            Else
                Dim row As New Dictionary(Of String, String)
                For i As Integer = 0 To header.Length - 1
                    row(header(i)) = cells(i)
                Next
                rows.Add(row)
            End If
        Next
        Return rows
    End Function

    Private Sub Near(what As String, got As Double, want As Double, k As Double, eps As Double, scale As Double)
        Dim tol As Double = k * eps * scale
        Ok(Math.Abs(got - want) <= tol, what & ": got " & got & ", want " & want & ", tolerance " & tol)
    End Sub

    Private Function Ext(r As Dictionary(Of String, String)) As Extrapolate
        Return If(r("ext") = "end", Extrapolate.EndPiece, Extrapolate.Error)
    End Function

    ' Form: numbers only (Double). Linear and PCHIP values, slopes and the area, as in the C# replay.
    Private Sub ReplayDouble(dir As String)
        Dim n As Integer = 0
        For Each r In Read(Path.Combine(dir, "points.tsv"))
            If r("error") <> "-" OrElse (r("item") <> "linear" AndAlso r("item") <> "pchip") Then Continue For
            Dim x As Double() = List(r("x")), y As Double() = List(r("y"))
            Dim t As Double = Parse(r("t"))
            Dim what As String = "points " & r("item") & " " & r("case") & " t=" & r("t")
            Dim eps As Double = Math.Pow(2, -52)
            If r("item") = "linear" Then
                Dim e As Eval2 = Interp.LinearEval(x, y, Ext(r), t)
                Near(what & " value", e.Value, Parse(r("value")), Parse(r("k")), eps, Parse(r("s0")))
            Else
                Dim e As Eval3 = Interp.CubicEval(x, y, Interp.PchipSlopes(x, y), Ext(r), t)
                Near(what & " value", e.Value, Parse(r("value")), Parse(r("k")), eps, Parse(r("s0")))
            End If
            n += 1
        Next
        Ok(n > 100, "double points replayed: " & n)
        For Each r In Read(Path.Combine(dir, "integrals.tsv"))
            If r("error") <> "-" OrElse r("item") <> "pchip" Then Continue For
            Dim x As Double() = List(r("x")), y As Double() = List(r("y"))
            Dim got As Double = Interp.CubicIntegral(x, y, Interp.PchipSlopes(x, y), Ext(r), Parse(r("a")), Parse(r("b")))
            Near("integral " & r("case"), got, Parse(r("integral")), Parse(r("k")), Math.Pow(2, -52), Parse(r("scale")))
            n += 1
        Next
        Console.WriteLine("double rows: " & n)
    End Sub

    ' Forms: array result and Single. PCHIP slopes in 64 bits and in 32 bits.
    Private Sub ReplaySlopes(dir As String)
        Dim n As Integer = 0
        For Each f32 As Boolean In {False, True}
            Dim eps As Double = If(f32, Math.Pow(2, -23), Math.Pow(2, -52))
            For Each r In Read(Path.Combine(dir, If(f32, "slopes_f32.tsv", "slopes.tsv")))
                If r("error") <> "-" OrElse r("item") <> "pchip" Then Continue For
                Dim x As Double() = List(r("x")), y As Double() = List(r("y"))
                Dim want As Double() = List(r("slopes"))
                Dim got As Double()
                If f32 Then
                    got = Interp.PchipSlopes(ToF(x), ToF(y)).Select(Function(v) CDbl(v)).ToArray()
                Else
                    got = Interp.PchipSlopes(x, y)
                End If
                Ok(got.Length = want.Length, "slopes length " & r("case"))
                For i As Integer = 0 To Math.Min(got.Length, want.Length) - 1
                    Near("slopes " & f32 & " " & r("case") & "[" & i & "]", got(i), want(i), Parse(r("k")), eps, Parse(r("scale")))
                Next
                n += 1
            Next
        Next
        Ok(n > 20, "slope rows replayed: " & n)
        Console.WriteLine("slope rows: " & n)
    End Sub

    ' Forms: record, measured number with a standard deviation.
    Private Sub RecordAndMeasured()
        Dim x As Double() = {0.0, 1.0, 2.0, 3.0, 4.0}
        Dim y As Double() = {0.0, 1.0, 8.0, 27.0, 64.0}
        Dim e As Eval3 = Interp.CubicEval(x, y, Interp.CubicSplineSlopes(x, y, [End].NotAKnot()), Extrapolate.Error, 2.5)
        Ok(Math.Abs(e.Value - 15.625) < 1.0E-12, "record value " & e.Value)
        Ok(Math.Abs(e.Derivative - 18.75) < 1.0E-12, "record slope " & e.Derivative)
        Ok(Math.Abs(e.SecondDerivative - 15.0) < 1.0E-12, "record curvature " & e.SecondDerivative)
        ' The hand case of the C# tests.
        Dim m = Interp.LinearU({0.0, 1.0}, {10.0, 20.0}, {0.2, 0.2}, 0.5)
        Ok(m.Value = 15.0 AndAlso Math.Abs(m.Uncertainty - 0.1414213562373095) < 1.0E-15, "LinearU " & m.Value & " " & m.Uncertainty)
        Dim p = Interp.PchipU({0.0, 1.0, 2.0}, {0.0, 1.0, 4.0}, {0.1, 0.1, 0.1}, 1.0)
        Ok(Math.Abs(p.Item1 - 1.0) < 1.0E-12, "PchipU at a knot " & p.Item1)
    End Sub

    ' Form: a rejected input. The exception has the kind and the field.
    Private Sub Rejected()
        Dim caught As Boolean = False
        Try
            Interp.PchipSlopes({0.0, 1.0, 1.0}, {1.0, 2.0, 3.0})
        Catch ex As InterpException
            caught = True
            Ok(ex.Kind = ErrorKind.NotIncreasing, "kind " & ex.Kind)
            Ok(ex.Field = "x", "field " & ex.Field)
            Ok(ex.Index.HasValue, "index")
        End Try
        Ok(caught, "no exception")
        Try
            Interp.PchipSlopes({0.0, 1.0}, {1.0})
            Ok(False, "no exception for a short list")
        Catch ex As InterpException
            Ok(ex.Kind = ErrorKind.LengthMismatch AndAlso ex.Field = "y", "length " & ex.Kind & " " & ex.Field)
        End Try
        Ok(Interp.PchipSlopes({0.0, 1.0, 2.0}, {0.0, 1.0, 4.0}).Length = 3, "the process goes on")
    End Sub

    ' Each function name in a table row of the page (first cell, in backticks) is a method of the assembly.
    Private Sub PageNames(page As String)
        Dim names As New HashSet(Of String)(GetType(Interp).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(mi) mi.Name))
        Dim found As Integer = 0
        For Each line As String In File.ReadAllLines(page)
            Dim m As Match = Regex.Match(line, "^\| `([A-Za-z0-9]+)` \|")
            If m.Success Then
                found += 1
                Ok(names.Contains(m.Groups(1).Value), "page names a missing function: " & m.Groups(1).Value)
            End If
        Next
        Ok(found >= 30, "functions in the table of the page: " & found)
    End Sub

    Function Main(args As String()) As Integer
        If args.Length < 2 Then
            Console.Error.WriteLine("usage: Tests FIXTURE_DIR PAGE")
            Return 2
        End If
        ReplayDouble(args(0))
        ReplaySlopes(args(0))
        RecordAndMeasured()
        Rejected()
        PageNames(args(1))
        Console.WriteLine($"{checks} checks, {failures} failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
