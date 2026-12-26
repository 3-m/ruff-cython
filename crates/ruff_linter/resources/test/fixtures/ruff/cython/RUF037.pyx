from collections import deque

# Python case
queue = deque([])  # RUF037
queue = deque(())  # RUF037
queue = deque({})  # RUF037

# Okay - with initial items
queue = deque([1, 2, 3])

# cdef function
cdef void deque_in_cdef():
    queue = deque([])  # RUF037
    queue = deque({})  # RUF037

# cpdef function
cpdef void deque_in_cpdef():
    queue = deque([])  # RUF037
    queue = deque({})  # RUF037

# cdef class
cdef class CythonClass:
    def method(self):
        queue = deque([])  # RUF037
        queue = deque(())  # RUF037
    
    cpdef cdef_method(self):
        queue = deque([])  # RUF037

# Okay
queue = deque([1, 2])
queue = deque(range(5))
