using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Interp;

internal static unsafe partial class Native
{
    static Native() => Loader.Register();
}

/// <summary>Interpolation over the C library ricemath_interp_capi. Methods taking double use the f64 form; those taking float use the f32 form.</summary>
public static unsafe partial class Interp
{
    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_interp_version()) ?? string.Empty;

    private const uint BitExpected = 1;
    private const uint BitFound = 2;
    private const uint BitIndex = 4;
    private const uint BitExpectedValue = 8;
    private const uint BitFoundValue = 16;

    private static void Fail(int status, in ErrorDetail d)
    {
        if (status == 0)
        {
            return;
        }

        int kindNumber = Native.rm_interp_error_kind(status);
        var kind = Enum.IsDefined((ErrorKind)kindNumber) ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        uint set = d.Set;
        throw new InterpException(
            kind,
            (status >> 8) - 1,
            Text(d.Field),
            Text(d.Reason),
            (set & BitExpected) != 0 ? d.Expected : null,
            (set & BitFound) != 0 ? d.Found : null,
            (set & BitIndex) != 0 ? d.Index : null,
            (set & BitExpectedValue) != 0 ? d.ExpectedValue : null,
            (set & BitFoundValue) != 0 ? d.FoundValue : null);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Text(in Field32 f) => Text(System.Runtime.InteropServices.MemoryMarshal.CreateReadOnlySpan(in f[0], 32));

    private static string Text(in Reason128 r) => Text(System.Runtime.InteropServices.MemoryMarshal.CreateReadOnlySpan(in r[0], 128));

    private static void SameLength(int expected, int found, string field)
    {
        if (expected != found)
        {
            throw InterpException.Local(ErrorKind.LengthMismatch, field, field + " has " + found + " values, expected " + expected, (ulong)expected, (ulong)found);
        }
    }
}
