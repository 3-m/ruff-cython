# PLR0203: no-staticmethod-decorator

# Python baseline - Missing staticmethod decorator (should fire)
class PyClass:
    def method():  # PLR0203
        return "static"
    method = staticmethod(method)

# Negative case - uses decorator
class GoodClass:
    @staticmethod
    def correct_method():
        return "static"

# cdef function with inner class
cdef void cdef_with_inner():
    class InnerClass:
        def method():  # PLR0203
            return "static"
        method = staticmethod(method)

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"
# (Would add cpdef case here but Cython doesn't support inner class definitions in cpdef)

# cdef class - should fire
cdef class CdefClass:
    def static_method(self):  # PLR0203
        return "static"
    static_method = staticmethod(static_method)
