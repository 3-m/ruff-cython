# PLE1307: bad-string-format-type

# Should fire: format type mismatch
print("%d" % "1")  # PLE1307

# Should not fire: format type matches
print("%d" % 1)

# Cython: cdef function case
cdef void cdef_func():
    print("%d" % "1")  # PLE1307
    cdef int x = 42
    print("%d" % x)

# Cython: cpdef function case
cpdef void cpdef_func():
    print("%d" % "1")  # PLE1307

# Cython: cdef class case
cdef class CythonClass:
    def method(self):
        print("%d" % "1")  # PLE1307
