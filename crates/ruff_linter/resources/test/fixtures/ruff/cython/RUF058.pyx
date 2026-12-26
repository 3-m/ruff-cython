from itertools import starmap
def dummy_func(x, y):
    return x + y

starmap(dummy_func, zip([1], [2]))  # RUF058
starmap(dummy_func, zip([1], [2], strict=True))  # RUF058

# cdef function
cdef void cdef_starmap():
    starmap(dummy_func, zip([1, 2], [3, 4]))  # RUF058

# cpdef function
cpdef void cpdef_starmap():
    starmap(dummy_func, zip([1], [2]))  # RUF058

# cdef class
cdef class StarmapClass:
    def method(self):
        return starmap(dummy_func, zip([1], [2]))  # RUF058
