# E301: blank-line-between-methods

# Python baseline
class A:
    def a(self):
        pass
    def b(self):  # E301
        pass

    def c(self):
        pass

# cdef class with cdef/cpdef methods
cdef class B:
    cdef int value
    
    def a(self):
        pass
    def b(self):  # E301
        pass

    cdef int c(self):
        return 0
    cdef int d(self):  # E301
        return 1

    cpdef int e(self):
        return 0
    cpdef int f(self):  # E301
        return 1

# Negative case
class C:
    def a(self):
        pass

    def b(self):
        pass

x = 1
