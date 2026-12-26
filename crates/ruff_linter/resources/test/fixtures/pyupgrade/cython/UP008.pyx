# UP008: super-call-with-parameters
# not-applicable(cdef): zero-argument `super()` is unsupported in Cython `cdef` methods
# not-applicable(cpdef): zero-argument `super()` is unsupported in Cython `cpdef` methods
# Python baseline
class A:
    def f(self):
        pass

class B(A):
    def f(self):
        super(B, self).f()  # UP008

    def g(self):
        super().f()

# cdef class with super() usage
cdef class CyA:
    def f(self):
        pass

cdef class CyB(CyA):
    def f(self):
        super(CyB, self).f()  # UP008

    cdef void cdef_method(self):
        super(CyB, self).f()

    cpdef method(self):
        super(CyB, self).method()
        return None

    @classmethod
    def class_method(cls):
        super(CyB, cls).f()

    @staticmethod
    def static_method(self):
        super(CyB, self).f()  # UP008

    def nested_method(self):
        def nested(self):
            super(CyB, self).f()

        nested(self)

    lambda_method = lambda self: super(CyB, self).f()

cdef class Outer(CyA):
    class Inner(CyA):
        def method(self):
            super(Inner, self).method()  # UP008
