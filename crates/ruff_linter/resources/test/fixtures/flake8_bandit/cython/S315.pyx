# suspicious-xml-expat-reader-usage in various contexts

from xml.sax import expatreader

# Python baseline
def py_fn():
    expatreader.create_parser()  # S315

# cdef function
cdef void c_fn():
    expatreader.create_parser()  # S315

# cpdef function
cpdef void cp_fn():
    expatreader.create_parser()  # S315

# cdef class with method
cdef class MyClass:
    def method(self):
        expatreader.create_parser()  # S315

# Negative
def ok_fn():
    x = 1
