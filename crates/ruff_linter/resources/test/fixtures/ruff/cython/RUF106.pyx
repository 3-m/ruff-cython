import os  # ruff: ignore[F401]
# ^ RUF106

cdef void cython_func():
    import sys  # ruff: ignore[F401]
    # ^ RUF106


cpdef void cpdef_func():
    import re  # ruff: ignore[F401]
    # ^ RUF106


cdef class MyClass:
    def method(self):
        import json  # ruff: ignore[F401]
        # ^ RUF106
