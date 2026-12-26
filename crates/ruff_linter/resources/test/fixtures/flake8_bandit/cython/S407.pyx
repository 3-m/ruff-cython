# suspicious-xml-expat-import in various contexts

# Python baseline
def py_fn():
    import xml.dom.expatbuilder  # S407

# cdef function
cdef void c_fn():
    import xml.dom.expatbuilder  # S407

# cpdef function
cpdef void cp_fn():
    import xml.dom.expatbuilder  # S407

# cdef class with method
cdef class MyClass:
    def method(self):
        import xml.dom.expatbuilder  # S407

# Negative
def ok_fn():
    import os
