# W191: tab-indentation

# Python baseline - tab indentation
if True:
	x = 1  # W191

# cdef function with tab indentation
cdef f_cdef():  # W191: cdef function
	cdef int a = 1  # W191
	return a  # W191

# cpdef function with tab indentation
cpdef f_cpdef():  # W191: cpdef function
	cdef int b = 2  # W191
	return b  # W191

# cdef class with tab indentation
cdef class C:  # W191: cdef class
	cdef int x  # W191
	
    # ^ W191
	def py_method(self):  # W191
		return self.x  # W191
	
    # ^ W191
	cdef c_method(self):  # W191
		return self.x  # W191
