# request-with-no-cert-validation in various contexts

import requests

# Python baseline
def py_fn():
    requests.get("https://example.com", verify=False)  # S501

# cdef function
cdef void c_fn():
    requests.get("https://example.com", verify=False)  # S501

# cpdef function
cpdef void cp_fn():
    requests.get("https://example.com", verify=False)  # S501

# cdef class with method
cdef class MyClass:
    def method(self):
        requests.get("https://example.com", verify=False)  # S501

# Negative
def ok_fn():
    requests.get("https://example.com", verify=True)
