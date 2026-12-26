# Test PLE0305: invalid-index-return-type

# Module-level Python: should fire
class PyClass:
    def __index__(self):
        return "2"  # PLE0305


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __index__(self):
            return "2"  # PLE0305


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __index__(self):
        return 2.5  # PLE0305


# Negative case: correct return type
class CorrectClass:
    def __index__(self):
        return 5
