# PLE2510: invalid-character-backspace

# Python baseline - contains backspace control character (BS)
x = ""  # PLE2510

# Negative case - uses escape sequence (should not fire)
y = "\b"

# cdef function with invalid backspace
cdef void cdef_invalid():
    z = ""  # PLE2510
    pass

# cdef function with valid escape
cdef void cdef_valid():
    w = "\b"
    pass

# cpdef function with invalid backspace
cpdef void cpdef_invalid():
    a = ""  # PLE2510
    pass

# cpdef function with valid escape
cpdef void cpdef_valid():
    b = "\b"
    pass

# cdef class with methods
cdef class CythonClass:
    def python_init(self):
        self.val = ""  # PLE2510
    
    def python_method(self):
        e = ""  # PLE2510
    
    cdef void cdef_method(self):
        c = ""  # PLE2510
    
    cpdef void cpdef_method(self):
        d = ""  # PLE2510
