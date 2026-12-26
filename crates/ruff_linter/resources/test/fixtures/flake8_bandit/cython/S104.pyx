# hardcoded-bind-all-interfaces in various contexts

# Python baseline
def py_fn():
    "0.0.0.0"  # S104

# cdef function
cdef void c_fn():
    "0.0.0.0"  # S104

# cpdef function
cpdef void cp_fn():
    "0.0.0.0"  # S104

# cdef class with method
cdef class MyClass:
    def method(self):
        "0.0.0.0"  # S104

# Negative
def ok_fn():
    "127.0.0.1"
