Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports RiceMath.Sampling

' Calls the C# assembly from Visual Basic and compares with the tables that the C# tests replay.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Private NotInheritable Class SplitMix64
        Private state As ULong

        Friend Sub New(seed As ULong)
            state = seed
        End Sub

        Friend Function NextWord() As ULong
            state = state + &H9E3779B97F4A7C15UL
            Dim z As ULong = state
            z = (z Xor (z >> 30)) * &HBF58476D1CE4E5B9UL
            z = (z Xor (z >> 27)) * &H94D049BB133111EBUL
            Return z Xor (z >> 31)
        End Function

        Friend Function Source() As NextU64
            Return New NextU64(AddressOf NextWord)
        End Function
    End Class

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Failures.Add(message)
        End If
    End Sub

    Private Function RepoFile(relative As String) As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi/include/ricemath_sampling.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("run the tests inside the repository")
        End If
        Return Path.Combine(dir, relative)
    End Function

    Private Function Rows(relative As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(RepoFile(relative))
            If line.Length = 0 OrElse line(0) = "#"c OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            result.Add(line.Split(vbTab(0)))
        Next
        Return result
    End Function

    Private Function Number(s As String) As Double
        Select Case s
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Part(tag As String, letter As Char, fallback As ULong) As ULong
        For Each p As String In tag.Split("/"c)
            Dim v As ULong
            If p.Length > 1 AndAlso p(0) = letter AndAlso ULong.TryParse(p.Substring(1), NumberStyles.None, CultureInfo.InvariantCulture, v) Then
                Return v
            End If
        Next
        Return fallback
    End Function

    Private Function Doubles(list As String) As Double()
        If list = "-" OrElse list.Length = 0 Then
            Return New Double() {}
        End If
        Return Array.ConvertAll(list.Split(","c), AddressOf Number)
    End Function

    ' The sample number of the row: the draw with the index i of the generator with the seed s.
    Private Function Bound(row As String(), eps As Double) As Double
        Return Number(row(7)) * eps * Number(row(6))
    End Function

    Private Function Within(y As Double, row As String(), eps As Double) As Boolean
        Dim o As Double = Number(row(4))
        Dim b As Double = Bound(row, eps)
        Dim ok As Boolean
        If b <= 0 Then
            ok = BitConverter.DoubleToInt64Bits(y) = BitConverter.DoubleToInt64Bits(o)
        Else
            ok = Math.Abs(y - o) <= b
        End If
        If ok AndAlso row(8) <> "-" Then
            Dim x As Double = Number(row(8))
            ok = Math.Abs(y - x) <= b + Math.Abs(x - o)
        End If
        Return ok
    End Function

    ' Form 1: numbers only (Double).
    Private Sub NormalDouble()
        Dim count As Integer = 0
        For Each r As String() In Rows("tests/fixtures/values.tsv")
            If r(0) <> "normal" OrElse r(3) <> "-" Then Continue For
            Dim a As Double() = Doubles(r(2))
            Dim g As New SplitMix64(Part(r(1), "s"c, 0UL))
            Dim src As NextU64 = g.Source()
            Dim y As Double = 0.0R
            For i As ULong = 0UL To Part(r(1), "i"c, 0UL)
                y = Sampling.Normal(a(0), a(1), src)
            Next
            Check(Within(y, r, Math.Pow(2, -52)), "normal " & r(1) & " " & r(2) & ": got " & y.ToString("R", CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count > 5, "normal (Double): only " & count & " rows")
    End Sub

    ' Form 2: Single.
    Private Sub NormalSingle()
        Dim count As Integer = 0
        For Each r As String() In Rows("tests/fixtures/values_f32.tsv")
            If r(0) <> "normal" OrElse r(3) <> "-" Then Continue For
            Dim a As Double() = Doubles(r(2))
            Dim g As New SplitMix64(Part(r(1), "s"c, 0UL))
            Dim src As NextU64 = g.Source()
            Dim y As Single = 0.0F
            For i As ULong = 0UL To Part(r(1), "i"c, 0UL)
                y = Sampling.Normal(CSng(a(0)), CSng(a(1)), src)
            Next
            Check(Within(CDbl(y), r, Math.Pow(2, -23)), "normal f32 " & r(1) & " " & r(2) & ": got " & y.ToString("R", CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count > 5, "normal (Single): only " & count & " rows")
    End Sub

    ' Form 3: array. The method takes a Span, and Visual Basic cannot pass a Span, so the test uses the
    ' method with a Span through a helper of the assembly when it exists, else it reports the fault.
    Private Sub ShuffleArray()
        Dim count As Integer = 0
        For Each r As String() In Rows("tests/fixtures/integers.tsv")
            If r(0) <> "shuffle" OrElse r(3) <> "-" Then Continue For
            Dim n As Integer = Integer.Parse(r(2), CultureInfo.InvariantCulture)
            Dim items(n - 1) As ULong
            For i As Integer = 0 To n - 1
                items(i) = CULng(i)
            Next
            Dim g As New SplitMix64(Part(r(1), "s"c, 0UL))
            Sampling.ShuffleU64(items, g.Source())
            Dim want As ULong() = If(r(4) = "-", New ULong() {}, Array.ConvertAll(r(4).Split(","c), Function(s As String) ULong.Parse(s, CultureInfo.InvariantCulture)))
            Check(items.SequenceEqual(want), "shuffle " & r(1) & " " & r(2))
            count += 1
        Next
        Check(count > 0, "shuffle: no rows")
    End Sub

    ' Form 4: structure (ReservoirSkip, a record struct).
    Private Sub SkipStructure()
        Dim g As New SplitMix64(7UL)
        Dim w As Double = 0.5R
        Dim s As ReservoirSkip = Sampling.ReservoirSkipNext(3UL, w, g.Source())
        Check(s.Slot < 3UL, "slot " & s.Slot)
        Check(w > 0.0R AndAlso w < 1.0R, "w " & w)
    End Sub

    ' Form 5: a rejected input. The exception has the kind and the field.
    Private Sub Rejected()
        Dim g As New SplitMix64(1UL)
        Dim caught As Boolean = False
        Try
            Sampling.Exponential(-1.0R, g.Source())
        Catch e As SamplingException
            caught = True
            Check(e.Kind = ErrorKind.InvalidInput, "kind " & e.Kind.ToString())
            Check(e.Field = "rate", "field " & e.Field)
        End Try
        Check(caught, "Exponential(-1) gave no error")
    End Sub

    ' Each function name of the page is a method of the assembly.
    Private Sub PageNames()
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Sampling).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name.ToLowerInvariant())
        Next
        Dim page As String() = File.ReadAllLines(RepoFile("vb/README.md"))
        Dim inFunctions As Boolean = False
        Dim count As Integer = 0
        For Each line As String In page
            If line = "## Functions" Then
                inFunctions = True
            ElseIf line = "## Release notes" Then
                inFunctions = False
            ElseIf inFunctions AndAlso (line.StartsWith("Function ", StringComparison.Ordinal) OrElse line.StartsWith("Sub ", StringComparison.Ordinal)) Then
                Dim name As String = line.Substring(line.IndexOf(" "c) + 1).Split("("c)(0)
                Check(methods.Contains(name.ToLowerInvariant()), "the page names " & name & ", the assembly has no such method")
                count += 1
            End If
        Next
        Check(count > 80, "page: only " & count & " function names")
    End Sub

    Private Sub RunTest(name As String, test As Action)
        Dim before As Integer = Failures.Count
        Try
            test()
        Catch e As Exception
            Failures.Add(name & ": " & e.ToString())
        End Try
        Console.WriteLine(name & ": " & If(Failures.Count = before, "ok", "FAILED"))
    End Sub

    Function Main() As Integer
        RunTest("NormalDouble", AddressOf NormalDouble)
        RunTest("NormalSingle", AddressOf NormalSingle)
        RunTest("ShuffleArray", AddressOf ShuffleArray)
        RunTest("SkipStructure", AddressOf SkipStructure)
        RunTest("Rejected", AddressOf Rejected)
        RunTest("PageNames", AddressOf PageNames)
        For Each f As String In Failures.Take(20)
            Console.WriteLine(f)
        Next
        Return If(Failures.Count = 0, 0, 1)
    End Function
End Module
