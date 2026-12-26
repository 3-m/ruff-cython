# request-without-timeout in various contexts

import requests

# Python baseline
def py_fn():
    requests.get("https://example.com")  # S113

# cdef function
cdef void c_fn():
    requests.get("https://example.com")  # S113

# cpdef function
cpdef void cp_fn():
    requests.get("https://example.com")  # S113

# cdef class with method
cdef class MyClass:
    def method(self):
        requests.get("https://example.com")  # S113

# Negative
def ok_fn():
    requests.get("https://example.com", timeout=5)
