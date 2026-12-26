# A003: builtin-attribute-shadowing
# Default values are evaluated eagerly in the class scope, so they resolve to
# the shadowing method on every Python version (unlike annotations, which are
# deferred from Python 3.14).

# Python baseline case
class PythonClass:
    @staticmethod
    def list() -> None:
        pass

    @staticmethod
    def repeat(factory=list):  # A003
        return factory()

# Cdef class case
cdef class CythonClass:
    @staticmethod
    def type():
        pass

    def value(self, factory=type):  # A003
        return factory()

# Cdef function case with local class
cdef void cdef_with_local_class():
    class LocalClass:
        @staticmethod
        def dict():
            pass
        
        def method(self, factory=dict):  # A003
            return factory()

# Cpdef function case
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"


# C methods shadow builtins in the class namespace just like Python methods.
cdef class CMethods:
    cdef int list(self):
        return 1

    def repeat(self, factory=list):  # A003
        return factory()

    cpdef int dict(self):
        return 2

    def mapping(self, factory=dict):  # A003
        return factory()

    cdef int bytes(self):  # no diagnostic: not referenced in the class body
        return 3


