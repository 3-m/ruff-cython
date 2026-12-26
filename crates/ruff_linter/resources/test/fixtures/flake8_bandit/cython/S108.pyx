# hardcoded-temp-file in various contexts

# Python baseline
def py_fn():
    open("/tmp/unsafe", "w")  # S108

# cdef function
cdef void c_fn():
    open("/tmp/unsafe", "w")  # S108

# cpdef function
cpdef void cp_fn():
    open("/tmp/unsafe", "w")  # S108

# cdef class with method
cdef class MyClass:
    def method(self):
        open("/tmp/unsafe", "w")  # S108

# Negative
def ok_fn():
    open("/safe/path", "w")
