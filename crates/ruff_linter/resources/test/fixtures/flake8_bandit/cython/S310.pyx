# suspicious-url-open-usage in various contexts

import urllib.request

# Python baseline
def py_fn():
    urllib.request.urlopen("file:///etc/passwd")  # S310

# cdef function
cdef void c_fn():
    urllib.request.urlopen("file:///etc/passwd")  # S310

# cpdef function
cpdef void cp_fn():
    urllib.request.urlopen("file:///etc/passwd")  # S310

# cdef class with method
cdef class MyClass:
    def method(self):
        urllib.request.urlopen("file:///etc/passwd")  # S310

# Negative
def ok_fn():
    urllib.request.urlopen("https://example.com")
