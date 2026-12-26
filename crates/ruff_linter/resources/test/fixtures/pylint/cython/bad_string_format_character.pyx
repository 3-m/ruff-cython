# PLE1300: bad-string-format-character

# Should fire: invalid format type 'z'
print("%z" % "1")  # PLE1300
print("{:z}".format("1"))  # PLE1300

# Should not fire: valid format type
print("%s" % "1")
print("{:s}".format("1"))

# Cython: cdef function case
cdef void cdef_func():
    print("%z" % "1")  # PLE1300
    cdef bytes fmt = b"%d"

# Cython: cpdef function case
cpdef void cpdef_func():
    print("%z" % "1")  # PLE1300

# Cython: cdef class case
cdef class CythonClass:
    def method(self):
        print("%z" % "1")  # PLE1300
