# Python case - should fire
x = 1 if True else 1  # RUF034

# Cython cdef function - should fire
cdef void cdef_useless_if():
    x = 1 if True else 1  # RUF034
    x = "a" if False else "a"  # RUF034
    x = 0.1 if True else 0.1  # RUF034

# Cython cpdef function - should fire
cpdef void cpdef_useless_if():
    x = 1 if True else 1  # RUF034
    x = "a" if False else "a"  # RUF034

# Cython class method - should fire
cdef class CythonClass:
    def method(self):
        x = 1 if True else 1  # RUF034
        x = "a" if False else "a"  # RUF034

# Okay
y = "a" if True else "b"
z = 1 if True else 2
