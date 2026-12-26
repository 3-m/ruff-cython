# Test TRY004: type-check-without-type-error

def py_isinstance_check(some_arg):
    # Python context - should fire for ValueError
    if isinstance(some_arg, int):
        pass
    else:
        raise ValueError("should be TypeError")  # TRY004

# Python baseline: good
def py_isinstance_good(val):
    if isinstance(val, str):
        pass
    else:
        raise TypeError("should be TypeError")  # silent

cdef void c_isinstance_check(object some_arg):
    # Cython context: cdef function with object parameter
    if isinstance(some_arg, int):
        pass
    else:
        raise ValueError("should be TypeError")  # TRY004

cpdef void cp_isinstance_check(object some_arg):
    # cpdef function
    if isinstance(some_arg, float):
        pass
    else:
        raise ValueError("should be TypeError")  # TRY004

cdef class CythonClass:
    def check_method(self, object val):
        # Cython context: cdef class method
        if isinstance(val, str):
            pass
        else:
            raise Exception("should be TypeError")  # TRY004
