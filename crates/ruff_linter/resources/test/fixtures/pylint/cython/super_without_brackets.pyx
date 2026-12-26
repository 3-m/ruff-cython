# Test PLW0245: super-without-brackets

# Cython: plain Python cdef class with def method
cdef class Derived:
    def method(self):
        return super.method()  # PLW0245

    cdef object c_method(self):
        return super.c_method()  # PLW0245

    cpdef object cp_method(self):
        return super.cp_method()  # PLW0245

# Negative: super() with brackets
class OtherDerived:
    def method(self):
        return super().method()
