cdef double scale(double value):
    printf(b"%f\n", value)
    return value * counter


cdef ulong_t widen(int n):
    return <ulong_t>n


cdef Flavour taste():
    return SWEET
