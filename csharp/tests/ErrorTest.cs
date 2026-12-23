using System;

namespace RiceMath.Sampling.Tests;

/// <summary>Checks the errors: input that the C library rejects, and a source that throws.</summary>
internal static class ErrorTest
{
    internal static void Run()
    {
        var rng = new Support.SplitMix64(1);
        try
        {
            Sampling.Exponential(-1.0, rng.Next);
            Support.Check(false, "Exponential(-1) gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
            Support.Check(e.Field == "rate", "field " + e.Field);
            Support.Check(e.ArgumentIndex == 0, "argument " + e.ArgumentIndex);
            Support.Check(e.Reason.Length > 0 && e.Message.Contains("rate", StringComparison.Ordinal), "message " + e.Message);
        }

        try
        {
            Sampling.AliasBuild(new ulong[] { 3, 0, 1 }, new ulong[2], new uint[3], new uint[3]);
            Support.Check(false, "a short threshold gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Kind == ErrorKind.InvalidInput && e.Field == "threshold", "short: " + e);
        }

        try
        {
            double w = 0.0;
            Sampling.ReservoirSkipNext(3, ref w, rng.Next);
            Support.Check(false, "w = 0 gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Field == "w", "w: " + e);
        }

        var boom = new InvalidOperationException("boom");
        try
        {
            Sampling.Gamma(2.5, 1.0, () => throw boom);
            Support.Check(false, "a source that throws gave no error");
        }
        catch (InvalidOperationException e)
        {
            Support.Check(ReferenceEquals(e, boom), "another exception came back");
        }

        // The process is still alive and the library still works after the failure.
        Support.Check(Sampling.UniformBelow(10, rng.Next) < 10, "the library does not work after an error");
        Support.Check(Sampling.Version.Length > 0, "the version is empty");
    }
}
