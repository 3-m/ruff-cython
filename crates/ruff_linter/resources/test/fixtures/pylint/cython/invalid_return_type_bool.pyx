# Test PLE0304: invalid-bool-return-type

# Module-level Python: should fire
class PyClass:
    def __bool__(self):
        return 2  # PLE0304


# Cython: fire in cdef function body
cdef void cdef_case():
    class DefClass:
        def __bool__(self):
            return 2  # PLE0304


# Cython: cpdef functions cannot have nested class definitions
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# Cython: fire in cdef class method
cdef class CythonClass:
    def __bool__(self):
        return "x"  # PLE0304


# Cython's `cdef class` `__bool__` slot accepts integer returns.
cdef class CythonClassInt:
    def __bool__(self):
        return 2  # no diagnostic


# Negative case: correct return type
class CorrectClass:
    def __bool__(self):
        if True:
            return True
        return False
