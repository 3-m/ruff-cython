# Test PLE0309: invalid-hash-return-type

# Module-level Python: should fire
class PyClass:
    def __hash__(self):
        return "2"  # PLE0309


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __hash__(self):
            return "2"  # PLE0309


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __hash__(self):
        return "2"  # PLE0309


# Negative case: correct return type
class CorrectClass:
    def __hash__(self):
        return 42
