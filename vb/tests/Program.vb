Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Extreme

Namespace VbTests
    Module Program
        Private failures As Integer
        Private root As String = String.Empty

        Function Main(args As String()) As Integer
            root = FindRoot()
            Dim stream As String = If(args.Length > 0, args(0), Path.Combine(root, "target", "vb", "fixture_results.tsv"))
            Run("replay of the shared data", Sub() Replay(stream))
            Run("array form", AddressOf ArrayForm)
            Run("measured number with a standard deviation", AddressOf MeasuredReplay)
            Run("rejected input", AddressOf RejectedInput)
            Run("function names of the page", AddressOf PageNames)
            Console.WriteLine(If(failures = 0, "Visual Basic tests: all passed", "Visual Basic tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
            Return If(failures = 0, 0, 1)
        End Function

        Private Sub Run(name As String, test As Action)
            Try
                test()
                Console.WriteLine("ok   " & name)
            Catch ex As Exception
                failures += 1
                Console.WriteLine("FAIL " & name & ": " & ex.Message)
            End Try
        End Sub

        Private Sub Check(condition As Boolean, message As String)
            If Not condition Then
                Throw New InvalidOperationException(message)
            End If
        End Sub

        Private Function FindRoot() As String
            Dim folder As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
            While folder IsNot Nothing AndAlso Not File.Exists(Path.Combine(folder.FullName, "capi", "include", "ricemath_extreme.h"))
                folder = folder.Parent
            End While
            If folder Is Nothing Then
                Throw New InvalidOperationException("repository root not found")
            End If
            Return folder.FullName
        End Function

        Private Function Decode(text As String) As Double()
            If text.Length = 0 Then
                Return New Double() {}
            End If
            Dim words As String() = text.Split(","c)
            Dim result(words.Length - 1) As Double
            For i As Integer = 0 To words.Length - 1
                result(i) = BitConverter.Int64BitsToDouble(Long.Parse(words(i), NumberStyles.HexNumber, CultureInfo.InvariantCulture))
            Next
            Return result
        End Function

        Private Function Bits(x As Double) As Long
            Return BitConverter.DoubleToInt64Bits(x)
        End Function

        ' The names of the function catalog, in the order of the data rows.
        Private Function Catalog() As List(Of String)
            Dim text As String = File.ReadAllText(Path.Combine(root, "wasm", "src", "lib.rs"))
            Dim part As String = text.Split(New String() {"pub const FUNCTION_NAMES:"}, 2, StringSplitOptions.None)(1).Split(New String() {"];"}, 2, StringSplitOptions.None)(0)
            Dim names As New List(Of String)()
            For Each m As Match In Regex.Matches(part, "c""(\w+)""")
                names.Add(m.Groups(1).Value)
            Next
            Return names
        End Function

        ' One function of each form: numbers only, Single, structure, and the rejected input.
        Private Sub Replay(stream As String)
            Dim names As List(Of String) = Catalog()
            Dim counts As New Dictionary(Of String, Integer)()
            Dim errorRows As Integer = 0
            For Each line As String In File.ReadLines(stream)
                If line.StartsWith("END ", StringComparison.Ordinal) Then
                    Continue For
                End If
                Dim f As String() = line.Split(ControlChars.Tab)
                Dim key As String = names(Integer.Parse(f(2), CultureInfo.InvariantCulture)) & If(f(1) = "f32", "_f32", String.Empty)
                If key <> "gev_cdf" AndAlso key <> "gev_cdf_f32" AndAlso key <> "gev_l_moments" Then
                    Continue For
                End If
                Dim a As Double() = Decode(f(4))
                Dim status As Integer = Integer.Parse(f(6), CultureInfo.InvariantCulture)
                Try
                    Dim actual As Double()
                    If key = "gev_cdf" Then
                        actual = New Double() {Extreme.GevCdf(a(0), a(1), a(2), a(3))}
                    ElseIf key = "gev_cdf_f32" Then
                        actual = New Double() {CDbl(Extreme.GevCdf(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3))))}
                    Else
                        Dim l As LMoments = Extreme.GevLMoments(a(0), a(1), a(2))
                        actual = New Double() {l.L1, l.L2, l.L3, l.T3}
                    End If
                    Check(status = 0, "expected an error: " & line)
                    Dim expected As Double() = Decode(f(5))
                    Check(actual.Length = expected.Length, "result length " & key)
                    For i As Integer = 0 To expected.Length - 1
                        Check(Bits(actual(i)) = Bits(expected(i)), "result bits " & key & " component " & i.ToString(CultureInfo.InvariantCulture))
                    Next
                Catch ex As ExtremeException
                    Dim code As Integer = CInt(ex.Kind)
                    If ex.Position.HasValue Then
                        code += 256 * (ex.Position.Value + 1)
                    End If
                    Check(code = status, "status " & key & ": expected " & status.ToString(CultureInfo.InvariantCulture) & ", got " & code.ToString(CultureInfo.InvariantCulture))
                    Check(If(ex.Field.Length = 0, "-", ex.Field) = f(7), "field " & key)
                    errorRows += 1
                End Try
                counts(key) = If(counts.ContainsKey(key), counts(key) + 1, 1)
            Next
            For Each key As String In New String() {"gev_cdf", "gev_cdf_f32", "gev_l_moments"}
                Check(counts.ContainsKey(key) AndAlso counts(key) > 5, "too few rows for " & key)
            Next
            Check(errorRows > 0, "no rejected row was replayed")
        End Sub

        ' Given a sample in an array, when the fit runs twice, then the results are equal and the scale is positive.
        Private Sub ArrayForm()
            Dim data As Double() = New Double() {2.2, 2.9, 3.1, 3.3, 3.6, 3.8, 4.1, 4.4, 4.7, 5.1, 5.9, 6.3}
            Dim fit As Params = Extreme.GevFitPwm(data)
            Dim again As Params = Extreme.GevFitPwm(data)
            Check(fit.Scale > 0 AndAlso Bits(fit.Loc) = Bits(again.Loc) AndAlso Bits(fit.Shape) = Bits(again.Shape), "fit differs")
        End Sub

        ' The reference rows of gev_cdf, with the tolerance of the C# test.
        Private Sub MeasuredReplay()
            Dim sd As Double() = New Double() {0.01, 0.02, 0.03, 0.005, 0.01}
            Dim rows As Integer = 0
            For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
                If line.Length = 0 OrElse line(0) = "#"c Then
                    Continue For
                End If
                Dim f As String() = line.Split(ControlChars.Tab)
                If f(0) <> "gev_cdf" Then
                    Continue For
                End If
                Dim v(7) As Double
                For i As Integer = 0 To 7
                    v(i) = Double.Parse(f(i + 1), CultureInfo.InvariantCulture)
                Next
                Dim result As UncertainResult = Extreme.GevCdf(New Measured(v(0), sd(0)), New Measured(v(1), sd(1)), New Measured(v(2), sd(2)), New Measured(v(3), sd(3)))
                If Not result.IsAvailable OrElse result.Warnings.Count > 0 Then
                    Continue For
                End If
                Check(Bits(result.Value) = Bits(Extreme.GevCdf(v(0), v(1), v(2), v(3))), "value bits differ")
                Dim sum As Double = 0
                For i As Integer = 0 To 3
                    Dim want As Double = v(4 + i)
                    Dim tol As Double = 0.000000001 * Math.Max(Math.Abs(want), 0.000001) + 0.00000000000001
                    Check(Math.Abs(result.Gradient(i) - want) <= tol, "gradient " & i.ToString(CultureInfo.InvariantCulture) & " differs")
                    sum += want * want * sd(i) * sd(i)
                Next
                Check(Math.Abs(result.StdDev - Math.Sqrt(sum)) <= 0.000001 * Math.Sqrt(sum) + 0.00000000000001, "std_dev differs")
                rows += 1
            Next
            Check(rows >= 4, "only " & rows.ToString(CultureInfo.InvariantCulture) & " reference rows")
        End Sub

        ' Given a scale below zero, when Visual Basic calls GevCdf, then the exception has the kind and the field.
        Private Sub RejectedInput()
            Dim caught As ExtremeException = Nothing
            Try
                Extreme.GevCdf(1.0, 0.0, -1.0, 0.1)
            Catch ex As ExtremeException
                caught = ex
            End Try
            Check(caught IsNot Nothing, "no exception")
            Check(caught.Kind = ErrorKind.InvalidInput, "kind")
            Check(caught.Field = "scale", "field")
            Check(caught.Reason.Length > 0, "reason")
        End Sub

        ' Given the function table of the page, when this runs, then each name is a method of the assembly.
        Private Sub PageNames()
            Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
            Dim names As New HashSet(Of String)()
            For Each m As Match In Regex.Matches(page, "^\| `([A-Za-z0-9]+)` \|", RegexOptions.Multiline)
                names.Add(m.Groups(1).Value)
            Next
            Check(names.Count > 40, "the table of the page has too few functions")
            Dim methods As New HashSet(Of String)()
            For Each info As MethodInfo In GetType(Extreme).GetMethods(BindingFlags.Public Or BindingFlags.Static)
                methods.Add(info.Name)
            Next
            For Each name As String In names
                Check(methods.Contains(name), "the page names " & name & ", the assembly has no such method")
            Next
        End Sub
    End Module
End Namespace
