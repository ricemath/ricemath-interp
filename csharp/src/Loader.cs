using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Interp;

/// <summary>Finds the C library: the file of RICEMATH_INTERP_LIB, else the library of the package, else the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_INTERP_LIB";

    private static int registered;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_interp_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_interp_capi.dylib"
        : "libricemath_interp_capi.so";

    internal static void Register()
    {
        if (Interlocked.Exchange(ref registered, 1) == 0)
        {
            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out nint h))
            {
                return h;
            }

            throw Missing("the file named by " + Variable + " (" + file + ") cannot be loaded");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        foreach (string dir in new[] { Path.Combine("runtimes", rid, "native"), string.Empty })
        {
            string candidate = Path.Combine(AppContext.BaseDirectory, dir, FileName);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint h))
            {
                return h;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out nint s))
        {
            return s;
        }

        throw Missing("no library was found");
    }

    private static DllNotFoundException Missing(string why) =>
        new("The ricemath-interp C library was not loaded: " + why + ". Set the environment variable " + Variable
            + " to the full path of the file " + FileName + ", or put " + FileName + " where the system finds it.");
}
