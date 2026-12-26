# Python case
def func():
		pass  # RUF054

# cdef function
cdef void test_cdef():
		pass  # RUF054

# cpdef function
cpdef void test_cpdef():
		pass  # RUF054

# cdef class
cdef class MyClass:
		pass  # RUF054

# OK - no indented form feeds
def ok_func():
	pass
