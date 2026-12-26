# E302: blank-lines-top-level

# Python baseline
x = 1

def f():  # E302
    pass


def g():
    pass

# cdef function
y = 2

cdef int cf():  # E302
    return 1


cdef int cg():
    return 2

# cpdef function
z = 3

cpdef int cpf():  # E302
    return 1


cpdef int cpg():
    return 2

# cdef class
w = 4

cdef class MyClass:  # E302
    pass


cdef class AnotherClass:
    pass

# Negative case
a = 1


b = 2

c = 3
