# assignment-to-os-environ

import os
from os import environ

# Python: should report
os.environ = {}  # B003

# Python: should NOT report
environ = {}  # fine, assigning to module-level name

class Object:
    os = None

o = Object()
# Should NOT report (not direct os.environ)
o.os.environ = {}


# cdef function: should report
cdef void c_fn():
    import os
    os.environ = {}  # B003


# cpdef function: should report
cpdef void cp_fn():
    import os
    os.environ = {}  # B003


# cdef class: should report
cdef class MyClass:
    def method(self):
        import os
        os.environ = {}  # B003
