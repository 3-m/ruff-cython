# PLW0642: self-or-cls-assignment
# not-applicable(cdef): rule scope "Checks for assignment of `self` and `cls` in instance and class methods respectively."
# not-applicable(cpdef): rule scope "Checks for assignment of `self` and `cls` in instance and class methods respectively."

# Python baseline: self reassignment in method
class Version:
    def add(self, other):
        self = self + other  # PLW0642
        return self

    @classmethod
    def superclass(cls):
        cls = cls.__mro__[-1]  # PLW0642
        return cls

# Cython: cdef class method - but assignment to self parameter might not trigger
# since the rule may only check Python class methods
cdef class CythonVersion:
    def cdef_add(self, other):
        self = self + other  # PLW0642
        return self

    def valid_add(self, other):
        result = self + other
        return result
