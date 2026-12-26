# PLE1310: bad-str-strip-call

# Should fire: duplicate characters in strip
s = "bar foo baz"
s.strip("bar baz ")  # PLE1310

# Should not fire: no duplicates
"bar foo baz".strip("abrz ")

# Cython: cdef function case
cdef void cdef_func():
    cdef str s = "test"
    s.strip("test")  # PLE1310

# Cython: cpdef function case
cpdef void cpdef_func():
    s = "test"
    s.strip("test")  # PLE1310

# Cython: cdef class case
cdef class CythonClass:
    def method(self):
        s = "test"
        s.strip("test")  # PLE1310
