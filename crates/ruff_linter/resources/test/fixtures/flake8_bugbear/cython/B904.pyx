# Python case - should fire
try:
    raise ValueError
except ValueError:
    raise TypeError  # B904

# Cython case in cpdef function
cpdef raise_in_except(str error_type):
    try:
        raise ValueError
    except ValueError:
        raise TypeError  # B904

# Cython case in cdef function
cdef void raise_in_except_cdef():
    try:
        raise ValueError
    except ValueError:
        raise TypeError  # B904

# Cython cdef class
cdef class ErrorRaiser:
    def raise_error(self):
        try:
            raise ValueError
        except ValueError:
            raise TypeError  # B904

# OK case: with from - should not fire
cdef void c_raise():
    try:
        raise ValueError
    except ValueError:
        raise RuntimeError("error") from None
