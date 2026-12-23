using System;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Sampling;

/// <summary>Carries a C# word source into one C call. An exception of the source does not cross the C call.</summary>
internal sealed unsafe class Callback : IDisposable
{
    private readonly NextU64 source;
    private GCHandle handle;
    private Exception? error;
    private ulong counter;

    internal Callback(NextU64 source)
    {
        ArgumentNullException.ThrowIfNull(source);
        this.source = source;
        handle = GCHandle.Alloc(this);
    }

    internal delegate* unmanaged[Cdecl]<nint, ulong> Function => &Next;

    internal nint Context => GCHandle.ToIntPtr(handle);

    internal static void Finish(Callback? callback, int code, in NativeDetail detail)
    {
        if (callback?.error is { } e)
        {
            ExceptionDispatchInfo.Capture(e).Throw();
        }

        if (code != 0)
        {
            throw SamplingException.From(code, in detail);
        }
    }

    public void Dispose()
    {
        if (handle.IsAllocated)
        {
            handle.Free();
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    private static ulong Next(nint context)
    {
        var self = (Callback)GCHandle.FromIntPtr(context).Target!;
        if (self.error is null)
        {
            try
            {
                return self.source();
            }
            catch (Exception e)
            {
                self.error = e;
            }
        }

        // After a failure the solve is cut short: it gets varied words so its loops end, and the result is dropped.
        self.counter += 0x9e3779b97f4a7c15UL;
        ulong z = self.counter;
        z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9UL;
        z = (z ^ (z >> 27)) * 0x94d049bb133111ebUL;
        return z ^ (z >> 31);
    }
}
