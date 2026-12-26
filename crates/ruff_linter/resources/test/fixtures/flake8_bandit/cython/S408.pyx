# suspicious-xml-minidom-import in various contexts

# Python baseline
def py_fn():
    import xml.dom.minidom  # S408

# cdef function
cdef void c_fn():
    import xml.dom.minidom  # S408

# cpdef function
cpdef void cp_fn():
    import xml.dom.minidom  # S408

# cdef class with method
cdef class MyClass:
    def method(self):
        import xml.dom.minidom  # S408

# Negative
def ok_fn():
    import os
