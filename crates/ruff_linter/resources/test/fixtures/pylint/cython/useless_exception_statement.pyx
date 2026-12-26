# Test PLW0133: useless-exception-statement

# Plain Python: exception as a statement
ValueError()  # PLW0133

# Cython cdef
cdef check_exception_cdef():
    TypeError()  # PLW0133
    return 1

# Cython cpdef
cpdef check_exception_cpdef():
    RuntimeError()  # PLW0133
    return 1

# Cython cdef class
cdef class ExceptionChecker:
    def check(self):
        IndexError()  # PLW0133
        return 1

# Valid case (should NOT fire)
def valid_raise():
    raise ValueError("This is valid")

# Negative: exception not instantiated
exc = ValueError("error")
