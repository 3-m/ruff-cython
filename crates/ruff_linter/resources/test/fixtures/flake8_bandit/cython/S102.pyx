# exec-builtin in various contexts

# Python baseline
def py_fn():
    exec("x = 1")  # S102

# cdef function
cdef void c_fn():
    exec("y = 2")  # S102

# cpdef function
cpdef void cp_fn():
    exec("w = 99")  # S102

# cdef class with method
cdef class MyClass:
    def method(self):
        exec("z = 3")  # S102

# Negative: no exec
def ok_fn():
    pass
