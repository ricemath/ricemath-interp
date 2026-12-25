using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Interp;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    TooFewPoints = 1,
    NotIncreasing = 2,
    NotFinite = 3,
    LengthMismatch = 4,
    BufferTooShort = 5,
    InvalidInput = 6,
    OutsideGrid = 7,
    OutOfRange = 8,
    NullPointer = 9,
    Panic = 10,
    UnknownError = 11,
}

/// <summary>What a curve or a surface does outside its points.</summary>
public enum Extrapolate
{
    Error = 0,
    EndPiece = 1,
}

/// <summary>The end condition of a cubic spline.</summary>
public enum EndKind
{
    NotAKnot = 0,
    Natural = 1,
    Clamped = 2,
    SecondDerivative = 3,
}

/// <summary>An end condition. Left and Right are used only by Clamped (slopes) and SecondDerivative.</summary>
public readonly record struct End(EndKind Kind, double Left, double Right)
{
    public static End NotAKnot() => new(EndKind.NotAKnot, 0, 0);

    public static End Natural() => new(EndKind.Natural, 0, 0);

    public static End Clamped(double left, double right) => new(EndKind.Clamped, left, right);

    public static End SecondDerivative(double left, double right) => new(EndKind.SecondDerivative, left, right);
}

/// <summary>A value and its first derivative.</summary>
public readonly record struct Eval2(double Value, double Derivative);

/// <summary>A value with its first and second derivatives.</summary>
public readonly record struct Eval3(double Value, double Derivative, double SecondDerivative);

/// <summary>A value of a surface with its slopes in x and in y.</summary>
public readonly record struct Surface(double Value, double Dx, double Dy);

/// <summary>The error of a call. Kind names the error; the other fields are those of the C error detail.</summary>
public sealed class InterpException : Exception
{
    internal InterpException(
        ErrorKind kind,
        int argumentPosition,
        string field,
        string reason,
        ulong? expected,
        ulong? found,
        ulong? index,
        double? expectedValue,
        double? foundValue)
        : base(Describe(kind, field, reason, index))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    public ErrorKind Kind { get; }

    /// <summary>Zero-based position of the C argument, or -1 when there is none.</summary>
    public int ArgumentPosition { get; }

    public string Field { get; }

    public string Reason { get; }

    public ulong? Expected { get; }

    public ulong? Found { get; }

    public ulong? Index { get; }

    public double? ExpectedValue { get; }

    public double? FoundValue { get; }

    internal static InterpException Local(ErrorKind kind, string field, string reason, ulong expected, ulong found) =>
        new(kind, -1, field, reason, expected, found, null, null, null);

    private static string Describe(ErrorKind kind, string field, string reason, ulong? index)
    {
        var sb = new StringBuilder(kind.ToString());
        if (field.Length > 0)
        {
            sb.Append(" (").Append(field);
            if (index.HasValue)
            {
                sb.Append('[').Append(index.Value).Append(']');
            }

            sb.Append(')');
        }

        if (reason.Length > 0)
        {
            sb.Append(": ").Append(reason);
        }

        return sb.ToString();
    }
}

[InlineArray(32)]
internal struct Field32
{
    private byte _b;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte _b;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeCurve
{
    public double* X;
    public double* Y;
    public double* D;
    public nuint N;
    public int Extrapolate;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeCurveF32
{
    public float* X;
    public float* Y;
    public float* D;
    public nuint N;
    public int Extrapolate;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEnd
{
    public int Kind;
    public double Left;
    public double Right;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEndF32
{
    public int Kind;
    public float Left;
    public float Right;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeGrid
{
    public double* X;
    public nuint Nx;
    public double* Y;
    public nuint Ny;
    public double* Z;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeGridF32
{
    public float* X;
    public nuint Nx;
    public float* Y;
    public nuint Ny;
    public float* Z;
}

/// <summary>What a grid function does outside the grid.</summary>
public enum Outside
{
    Error = 0,
    Edge = 1,
    Extend = 2,
}

/// <summary>The kernel of a radial basis function fit.</summary>
public enum RbfKernel
{
    ThinPlate = 0,
    Cubic = 1,
    Gaussian = 2,
    Multiquadric = 3,
}
