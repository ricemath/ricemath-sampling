using System;
using System.Runtime.InteropServices;

namespace RiceMath.Sampling;

/// <summary>Supplies 64 uniform random bits for each call. The quality of the source sets the quality of the samples.</summary>
/// <returns>A 64-bit word.</returns>
public delegate ulong NextU64();

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An argument is outside the allowed range.</summary>
    InvalidInput = 1,

    /// <summary>The call has no value for these arguments.</summary>
    NoValue = 2,

    /// <summary>The method did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null, for example an empty default span.</summary>
    NullPointer = 4,

    /// <summary>The C library stopped with an internal fault.</summary>
    Panic = 5,

    /// <summary>The kind is not known to this version.</summary>
    UnknownError = 6,
}

/// <summary>The result of <see cref="Sampling.ReservoirSkipNext(ulong, ref double, NextU64)"/>.</summary>
/// <param name="Skip">How many items to skip before the next item enters the reservoir.</param>
/// <param name="Slot">The reservoir slot that the next item replaces.</param>
public readonly record struct ReservoirSkip(ulong Skip, ulong Slot);

/// <summary>An error of the C library, with the error kind and the fields of the detail.</summary>
public sealed class SamplingException : Exception
{
    internal SamplingException(ErrorKind kind, int? argumentIndex, uint set, ulong expected, ulong found, ulong index, double expectedValue, double foundValue, string field, string reason)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        ArgumentIndex = argumentIndex;
        Expected = (set & 1) != 0 ? expected : null;
        Found = (set & 2) != 0 ? found : null;
        Index = (set & 4) != 0 ? index : null;
        ExpectedValue = (set & 8) != 0 ? expectedValue : null;
        FoundValue = (set & 16) != 0 ? foundValue : null;
        Field = field;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument at fault, or null.</summary>
    public int? ArgumentIndex { get; }

    /// <summary>The expected integer, or null when the library gave none.</summary>
    public ulong? Expected { get; }

    /// <summary>The integer found, or null when the library gave none.</summary>
    public ulong? Found { get; }

    /// <summary>The index at fault, or null when the library gave none.</summary>
    public ulong? Index { get; }

    /// <summary>The expected number, or null when the library gave none.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The number found, or null when the library gave none.</summary>
    public double? FoundValue { get; }

    /// <summary>The name of the argument or field at fault; empty when none.</summary>
    public string Field { get; }

    /// <summary>A short reason; empty when none.</summary>
    public string Reason { get; }

    private static string Describe(ErrorKind kind, string field, string reason) =>
        kind + (field.Length == 0 ? string.Empty : " in " + field) + (reason.Length == 0 ? string.Empty : ": " + reason);

    internal static unsafe SamplingException From(int code, in NativeDetail d)
    {
        int raw = Native.ErrorKind(code);
        ErrorKind kind = raw is >= 1 and <= 5 ? (ErrorKind)raw : ErrorKind.UnknownError;
        int? arg = code >= 256 ? (code >> 8) - 1 : null;
        fixed (NativeDetail* p = &d)
        {
            string field = Marshal.PtrToStringUTF8((nint)p->Field) ?? string.Empty;
            string reason = Marshal.PtrToStringUTF8((nint)p->Reason) ?? string.Empty;
            return new SamplingException(kind, arg, p->Set, p->Expected, p->Found, p->Index, p->ExpectedValue, p->FoundValue, field, reason);
        }
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
