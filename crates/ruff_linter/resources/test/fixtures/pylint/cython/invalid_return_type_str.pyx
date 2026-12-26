# Test PLE0307: invalid-str-return-type

# Module-level Python: should fire
class PyClass:
    def __str__(self):
        return True  # PLE0307


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __str__(self):
            return True  # PLE0307


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __str__(self):
        return 42  # PLE0307


# Negative case: correct return type
class CorrectClass:
    def __str__(self):
        return "hello"
