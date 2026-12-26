# Test PLE0302: unexpected-special-method-signature
# cython-rejects: "Special method __bool__ has wrong number of arguments"

# Module-level Python: should fire
class PyClass:
    def __bool__(self, x):  # PLE0302
        return True


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __bool__(self, x):  # PLE0302
            return True


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __bool__(self, x):  # PLE0302
        return True


# Negative case: correct signature
class CorrectClass:
    def __bool__(self):
        return True
