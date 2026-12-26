# UP015: redundant-open-modes
# Python baseline
open("f", "r")  # UP015
open("f", "w")

# cdef function
cdef object cdef_open():
    f = open("file1.txt", "r")  # UP015
    return f

# cpdef function
cpdef object cpdef_open():
    f = open("file2.txt", "r")  # UP015
    return f

# In cdef class
cdef class OpenClass:
    cdef method(self):
        f = open("file3.txt", "r")  # UP015
        return f
    
    cpdef method2(self):
        f = open("file4.txt", "r")  # UP015
        return f
