# SIM114: if-with-same-arms
# Test in Python context
a = True
c = False
if a:  # SIM114
    x = 1
elif c:
    x = 1

def python_func(x):
    if x == 1:  # SIM114
        result = "same"
    elif x == 2:
        result = "same"

# cdef function
cdef cdef_func(int x):
    if x == 1:  # SIM114
        y = 1
    elif x == 2:
        y = 1

# cpdef function
cpdef cpdef_func(int x):
    if x == 1:  # SIM114
        y = 1
    elif x == 2:
        y = 1

# cdef class
cdef class MyClass:
    cdef int value
    
    cdef cdef_method(self, int x):
        if x == 1:  # SIM114
            y = 1
        elif x == 2:
            y = 1
    
    cpdef cpdef_method(self, int x):
        if x == 1:  # SIM114
            y = 1
        elif x == 2:
            y = 1
    
    def python_method(self, x):
        if x == 1:  # SIM114
            y = 1
        elif x == 2:
            y = 1

# Negative case - different bodies
def negative_func(x):
    if x == 1:
        y = 1
    elif x == 2:
        y = 2
