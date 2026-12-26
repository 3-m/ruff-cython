# PYI013: ellipsis-in-non-empty-class-body

# Python baseline
class Python:
    ...  # PYI013
    value = 1

class PythonEmpty: ...

# Python class defined in a cdef function
cdef void cdef_func():
    class Local:
        ...  # PYI013
        value = 1

# not-applicable(cpdef): a class can't be defined in a cpdef function (cython error "closures inside cpdef functions not yet supported")

# cdef class: the ellipsis is redundant next to a declaration
cdef class Declared:
    cdef int value
    ...  # PYI013

# cdef class whose only statement is an ellipsis
cdef class EmptyBlock:
    ...

# A cdef class with methods
cdef class WithMethods:
    ...  # PYI013

    cdef int c_method(self):
        return 1

    cpdef int cp_method(self):
        return 2

# A class defined in a method
cdef class Holder:
    def method(self):
        class Inner:
            ...  # PYI013
            value = 1
