# First steps with pyrmathinterp

Interpolation estimates values between known points. This library also gives
slopes and integrals. Run these cells in order. Python 3.11 or later is needed.
The examples use double precision. Install version 0.1.2, then import it.

```python
%pip install -q pyrmathinterp==0.1.2
import pyrmathinterp as rm
```

## Fit a cubic spline

Time is in seconds and distance is in metres. We know the speed at both ends:
0 m/s and 12 m/s. A clamped spline uses these speeds as its end conditions.
Natural ends instead set the second derivatives to zero.
This is the [spline guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/fit-cubic-splines-with-end-conditions.md) example.

```python
time_s = [0.0, 1.0, 2.0]
distance_m = [0.0, 1.0, 8.0]
end = (rm.EndKind.CLAMPED, 0.0, 12.0)
slopes = rm.cubic_spline_slopes(time_s, distance_m, end)
spline_value = rm.cubic_eval(time_s, distance_m, slopes, 1.5)[0]
spline_value
```

## Keep monotone data monotone

PCHIP avoids overshoot between knots. Here the distance stays at 1 m from
1 s to 2 s. Slopes have units m/s. The result at 1.5 s stays on this plateau.
See the [PCHIP guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/interpolate-monotone-data-with-pchip.md).

```python
monotone_time_s = [0.0, 1.0, 2.0, 3.0]
monotone_distance_m = [0.0, 1.0, 1.0, 2.0]
monotone_slopes = rm.pchip_slopes(monotone_time_s, monotone_distance_m)
monotone_value = rm.cubic_eval(
    monotone_time_s, monotone_distance_m, monotone_slopes, 1.5
)[0]
print("distance (m):", monotone_value)
print("plateau slopes (m/s):", monotone_slopes[1:3])
```

## Interpolate a grid

Both axes are in metres. Temperature is in kelvin.
Store all y values for the first x before moving to the next x.
Both methods return temperature in K and gradients in K/m.
This [grid guide](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/interpolate-a-rectilinear-grid.md)
example uses a plane, so bilinear and bicubic results agree.

```python
x_m = [0.0, 1.0]
y_m = [0.0, 2.0]
temperature_k = [2.0, 8.0, 1.0, 7.0]
grid_linear = rm.bilinear(x_m, y_m, temperature_k, (0.5, 1.0))
grid_slopes = rm.bicubic_slopes(x_m, y_m, temperature_k)
grid_cubic = rm.bicubic(x_m, y_m, temperature_k, grid_slopes, (0.5, 1.0))
print("bilinear (K, K/m, K/m):", (grid_linear.value, grid_linear.dx, grid_linear.dy))
print("bicubic (K, K/m, K/m):", (grid_cubic.value, grid_cubic.dx, grid_cubic.dy))
```

## Include measurement uncertainty

The two distance readings have independent standard uncertainties of 0.1 m.
The query time is exact. `linear_u` propagates those uncertainties to the
interpolated distance. It does not estimate error from choosing a straight line.

```python
value_m, uncertainty_m = rm.linear_u([0.0, 1.0], [0.0, 1.0], [0.1, 0.1], 0.5)
print(f"distance: {value_m:.12g} m; standard uncertainty: {uncertainty_m:.12g} m")
```

## Read an error

The spline time range ends at 2 s. Asking for 3 s raises `OutsideGridError`.
The `kind_name` field names the error. Choose a time inside the measured range.
Continuing an end piece requires an explicit extrapolation rule and care.

```python
try:
    rm.cubic_eval(time_s, distance_m, slopes, 3.0)
except rm.OutsideGridError as error:
    print("error:", error.kind_name)
```

## Make a table

This loop prints spline distance in metres at five times in seconds.

```python
print("time (s) | distance (m)")
for t_s in [0.0, 0.5, 1.0, 1.5, 2.0]:
    distance = rm.cubic_eval(time_s, distance_m, slopes, t_s)[0]
    print(f"{t_s:.1f} | {distance:.6f}")
```

## Exercise and answer

What speed does the clamped spline give at 1.5 s? Predict its unit before
running this cell. Answer: the second result of `cubic_eval` is speed in m/s.

```python
speed_m_per_s = rm.cubic_eval(time_s, distance_m, slopes, 1.5)[1]
print(f"speed: {speed_m_per_s:.12g} m/s")
```

## Optional picture

If matplotlib is installed, this cell creates a distance plot.
It prints nothing. The saved notebook contains no picture.
In a notebook, call `plt.show()` in a new cell to display the plot.

```python
try:
    import matplotlib
    import matplotlib.pyplot as plt
except ImportError:
    pass
else:
    plot_times_s = [i / 20 for i in range(41)]
    plot_distance_m = [rm.cubic_eval(time_s, distance_m, slopes, t)[0] for t in plot_times_s]
    fig, ax = plt.subplots()
    ax.plot(plot_times_s, plot_distance_m)
    ax.set_xlabel("time (s)")
    ax.set_ylabel("distance (m)")
    plt.close(fig)
```

## Next steps

Read the [Python function page](https://github.com/ricemath/ricemath-interp/blob/main/python/README.md#functions)
for arguments and errors. Read the [source](https://github.com/ricemath/ricemath-interp/tree/main/python/pyrmathinterp)
to see the Python bindings.
