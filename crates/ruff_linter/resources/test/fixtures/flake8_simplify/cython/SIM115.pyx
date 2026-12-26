# SIM115: open-file-with-context-handler

# Python case - should trigger
def test1():
    file = open("foo.txt")  # SIM115
    file.close()

# Python case - correct usage - should not trigger
def test2():
    with open("foo.txt") as file:
        pass

# Cython function with Python types - should trigger
def python_open():
    file = open("foo.txt")  # SIM115
    file.close()

# Cython cdef function with Python types - should trigger
cdef python_open_cdef():
    file = open("foo.txt")  # SIM115
    file.close()

# Cython cpdef function - should trigger
cpdef python_open_cpdef():
    file = open("foo.txt")  # SIM115
    file.close()

# Cython function in a cdef class - should trigger
cdef class FileHandler:
    def open_file(self):
        file = open("foo.txt")  # SIM115
        file.close()
    
    cdef open_file_cdef(self):
        file = open("foo.txt")  # SIM115
        file.close()
