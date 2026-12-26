# suspicious-xml-sax-import in various contexts

# Python baseline
def py_fn():
    import xml.sax  # S406

# cdef function
cdef void c_fn():
    import xml.sax  # S406

# cpdef function
cpdef void cp_fn():
    import xml.sax  # S406

# cdef class with method
cdef class MyClass:
    def method(self):
        import xml.sax  # S406

# Negative
def ok_fn():
    import os
