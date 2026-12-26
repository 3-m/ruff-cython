from os.path import commonprefix

# Python baseline - Should trigger
result = commonprefix(['/path/one', '/path/two'])  # RUF071

# In Python function
def func():
    return commonprefix(['a', 'b'])  # RUF071

# In cdef function
cdef void cdef_func():
    result = commonprefix(['/path/one', '/path/two'])  # RUF071

# In cpdef function
cpdef void cpdef_func():
    result = commonprefix(['/path/one', '/path/two'])  # RUF071

# In cdef class
cdef class MyClass:
    def method(self):
        return commonprefix(['a', 'b'])  # RUF071
