# Test PLE0303: invalid-length-return-type

# Module-level Python: should fire
class PyClass:
    def __len__(self):
        return "2"  # PLE0303


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __len__(self):
            return "2"  # PLE0303


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __len__(self):
        return "2"  # PLE0303


# Negative case: correct return type
class CorrectClass:
    def __len__(self):
        return 2
