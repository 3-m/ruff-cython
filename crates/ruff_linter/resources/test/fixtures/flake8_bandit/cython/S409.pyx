# suspicious-xml-pulldom-import in various contexts

# Python baseline
def py_fn():
    import xml.dom.pulldom  # S409

# cdef function
cdef void c_fn():
    import xml.dom.pulldom  # S409

# cpdef function
cpdef void cp_fn():
    import xml.dom.pulldom  # S409

# cdef class with method
cdef class MyClass:
    def method(self):
        import xml.dom.pulldom  # S409

# Negative
def ok_fn():
    import os
