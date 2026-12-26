# E401: multiple-imports-on-one-line
import os, sys  # E401
import re


# cdef version
cdef int cdef_f():
    import json, csv  # E401
    return 0


# cpdef version
cpdef int cpdef_f():
    import xml, pickle  # E401
    return 0


# cdef class version
cdef class MyClass:
    def method(self):
        import glob, shutil  # E401
