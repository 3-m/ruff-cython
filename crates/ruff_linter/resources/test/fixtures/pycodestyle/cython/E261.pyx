# E261: too-few-spaces-before-inline-comment

# Python baseline
x = 1 # E261
y = 1  # fine

# cdef function
cdef int cdef_func():
    a = 1 # E261
    b = 1  # fine
    return a

# cpdef function
cpdef int cpdef_func():
    c = 1 # E261
    d = 1  # fine
    return c

# cdef class
cdef class MyClass:
    cdef int value
    
    def __init__(self):
        self.value = 1 # E261
        self.value = 1  # fine

# Negative case (should not report)
z = 1  # ok

# Comment text inside a debug replacement field is rendered verbatim.
value = f'''{
40 #comment
+  ### plus
2 = #two
}'''
