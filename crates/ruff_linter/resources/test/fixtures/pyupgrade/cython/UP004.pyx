# UP004: useless-object-inheritance
# Python baseline
class A(object):  # UP004
    pass

class B(A):
    pass

# cdef function with inner class definition
cdef void cdef_outer():
    class InnerA(object):  # UP004
        pass

# cpdef not applicable to class definitions (closure error)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# cdef class: object is still redundant in Cython as in Python
cdef class CyA(object):  # UP004
    pass

cdef class CyB:
    def method(self):
        pass

# def in cdef class
cdef class CyC(object):  # UP004
    def method(self):
        pass
