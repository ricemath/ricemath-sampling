Imports System
Imports System.Globalization
Imports RiceMath.Sampling

Module Example
    Private State As ULong = 42UL

    ' A small random source (SplitMix64), seeded with 42.
    Private Function NextWord() As ULong
        State = State + &H9E3779B97F4A7C15UL
        Dim z As ULong = State
        z = (z Xor (z >> 30)) * &HBF58476D1CE4E5B9UL
        z = (z Xor (z >> 27)) * &H94D049BB133111EBUL
        Return z Xor (z >> 31)
    End Function

    Sub Main()
        Dim source As New NextU64(AddressOf NextWord)
        Dim x As Double = Sampling.Normal(10.0R, 2.0R, source)
        Console.WriteLine("Normal: " & x.ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("Die: " & (Sampling.UniformBelow(6UL, source) + 1UL).ToString(CultureInfo.InvariantCulture))
        Try
            Sampling.Exponential(-1.0R, source)
        Catch e As SamplingException
            Console.WriteLine("Error: " & e.Kind.ToString() & " in " & e.Field & ": " & e.Reason)
        End Try
    End Sub
End Module
