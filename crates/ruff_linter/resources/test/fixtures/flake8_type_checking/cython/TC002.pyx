# TC002: typing-only-third-party-import
# A well-known PyPI package name (not stdlib, not relative) is classified third-party
# by default, without needing project configuration.

def f():
    import numpy  # TC002

    x: numpy

# Python negative case: runtime use (should not fire)
def f2():
    import numpy

    print(numpy)

# Cython cdef function - gap: rule does not report inside cdef
cdef void cdef_func():
    import numpy  # TC002
    x: numpy

# Cython cpdef function - gap: rule does not report inside cpdef
cpdef void cpdef_func():
    import numpy  # TC002
    y: numpy

# Cython context: cdef class method
cdef class Example:
    def method(self):
        import numpy  # TC002

        z: numpy
