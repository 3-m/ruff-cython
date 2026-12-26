# Test PLR0206: Property with parameters

# Python class with @property and parameters (should fire)
class PythonClass:
    @property
    def prop(self, value):  # PLR0206
        return value

# Correct property (should not fire)
class CorrectClass:
    def __init__(self):
        self._y = 20
    
    @property
    def y(self):  # correct, no parameters
        return self._y

# cdef function with inner class
cdef void cdef_with_property():
    class InnerClass:
        @property
        def prop(self, value):  # PLR0206
            return value

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# not-applicable(cdef class): cython error "Special method __get__ has wrong number of arguments"
