# suspicious-xml-etree-import in various contexts

# Python baseline
def py_fn():
    import xml.etree.ElementTree  # S405

# cdef function
cdef void c_fn():
    import xml.etree.ElementTree  # S405

# cpdef function
cpdef void cp_fn():
    import xml.etree.ElementTree  # S405

# cdef class with method
cdef class MyClass:
    def method(self):
        import xml.etree.ElementTree  # S405

# Negative
def ok_fn():
    import os
