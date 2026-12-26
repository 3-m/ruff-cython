# ssl-with-no-version in various contexts

import ssl

# Python baseline
def py_fn():
    ssl.wrap_socket()  # S504

# cdef function
cdef void c_fn():
    ssl.wrap_socket()  # S504

# cpdef function
cpdef void cp_fn():
    ssl.wrap_socket()  # S504

# cdef class with method
cdef class MyClass:
    def method(self):
        ssl.wrap_socket()  # S504

# Negative
def ok_fn():
    ssl.wrap_socket(ssl_version=ssl.PROTOCOL_TLSv1_2)
