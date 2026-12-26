# not-applicable(cdef): cython error "'yield' not supported here"
# not-applicable(cpdef): cython error "'yield' not supported here"

cdef class PythonInit:
    def __init__(self):
        yield  # PLE0100


cdef class CythonInit:
    def __init__(self):
        yield from ()  # PLE0100


cdef class OtherMethod:
    def generate(self):
        yield
