# D106: undocumented-public-nested-class
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"
# not-applicable(cdef class): cython error "class definition not allowed here"
class PythonOuter:
    """Outer class."""

    class Inner:  # D106
        pass


# Test D106 with cdef function - nested class inside cdef function (REPORTED)
cdef void func_with_inner():
    class Inner:  # D106
        pass
