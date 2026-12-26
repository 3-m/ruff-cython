# Test PLE0308: invalid-bytes-return-type

# Module-level Python: should fire
class PyClass:
    def __bytes__(self):
        return 2  # PLE0308


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __bytes__(self):
            return 2  # PLE0308


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __bytes__(self):
        return "bytes"  # PLE0308


# Negative case: correct return type
class CorrectClass:
    def __bytes__(self):
        return b"hello"
