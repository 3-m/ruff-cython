# Test: RUF066 - property-without-return
# not-applicable(cdef, cpdef): rule scope "Detects class `@property` methods that does not have a `return` statement"

# Python baseline case
class MyClass:
    @property
    def prop1(self):  # RUF066
        x = 1
        # missing return

    @property
    def prop2(self):  # RUF066
        "docstring"
        value = 42  # expression but no return


# OK: property with return
class GoodClass:
    @property
    def prop(self):
        return "value"


# Cython: cdef class with property (rule does check inside Cython classes)
cdef class CythonClass:
    @property
    def value_prop(self):  # RUF066
        # missing return - rule checks inside Cython classes
        x = 1
