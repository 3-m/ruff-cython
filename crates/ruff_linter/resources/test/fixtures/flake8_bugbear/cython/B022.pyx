import contextlib
from contextlib import suppress

# Python case: suppress with no arguments
with contextlib.suppress():  # B022
    raise ValueError

# Cython cdef function
cdef void cdef_test_suppress():
    with suppress():  # B022
        raise ValueError("Cython error")

# Cython cpdef function
cpdef void cpdef_test_suppress():
    with suppress():  # B022
        raise ValueError("cpdef context")

# Cython cdef class
cdef class SuppressChecker:
    def check_suppress(self):
        with suppress():  # B022
            raise ValueError("class method")

# OK case: suppress with exception
with contextlib.suppress(ValueError):
    raise ValueError
