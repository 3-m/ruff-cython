# hardcoded-password-func-arg in various contexts

def sink(**kwargs):
    pass

# Python baseline
def py_fn():
    sink(password="secret")  # S106

# cdef function
cdef void c_fn():
    sink(password="secret")  # S106

# cpdef function
cpdef void cp_fn():
    sink(password="secret")  # S106

# cdef class with method
cdef class MyClass:
    def method(self):
        sink(password="secret")  # S106

# Negative
def ok_fn():
    sink(password="")
