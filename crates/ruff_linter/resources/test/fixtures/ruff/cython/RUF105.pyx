import os  # noqa: F401
# ^ RUF105

cdef void cython_func():
    import sys  # noqa: F401
# ^ RUF105


cpdef void cpdef_func():
    import re  # noqa: F401
# ^ RUF105


cdef class MyClass:
    cdef int value
    
    def __init__(self):
        import json  # noqa: F401
# ^ RUF105
