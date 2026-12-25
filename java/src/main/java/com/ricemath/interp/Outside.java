package com.ricemath.interp;

/** What a grid function does for a point outside the grid. */
public enum Outside {
    /** Give an error. */
    ERROR(0),
    /** Use the nearest edge of the grid; the slope on that axis is 0. */
    EDGE(1),
    /** Continue the end cell. */
    EXTEND(2);

    final int value;

    Outside(int value) {
        this.value = value;
    }
}
