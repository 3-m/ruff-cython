# not-applicable(cdef, cpdef): rule scope "Checks for classes that implement"
cdef int __eq__(object self, object other):
    return 1


# not-applicable(cdef, cpdef): rule scope "Checks for classes that implement"
cpdef int __eq_cpdef__(object self, object other):
    return 1


cdef class MissingHash:  # PLW1641
    def __eq__(self, other):
        return self is other


cdef class HasHash:
    def __eq__(self, other):
        return self is other

    def __hash__(self):
        return 0


# Regular Python class (also should fire)
class PythonMissingHash:  # PLW1641
    def __eq__(self, other):
        return self is other


class PythonHasHash:
    def __eq__(self, other):
        return self is other
    
    def __hash__(self):
        return 0
