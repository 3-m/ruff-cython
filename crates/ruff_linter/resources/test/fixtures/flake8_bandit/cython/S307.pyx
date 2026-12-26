# suspicious-eval-usage in various contexts

# Python baseline
def py_fn():
    eval("1 + 1")  # S307

# cdef function
cdef void c_fn():
    eval("1 + 1")  # S307

# cpdef function
cpdef void cp_fn():
    eval("1 + 1")  # S307

# cdef class with method
cdef class MyClass:
    def method(self):
        eval("1 + 1")  # S307

# Negative
def ok_fn():
    x = 1 + 1
