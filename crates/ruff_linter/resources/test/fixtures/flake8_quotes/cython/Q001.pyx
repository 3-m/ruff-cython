# Q001: bad-quotes-multiline-string
# By default, flake8-quotes prefers double quotes for multiline strings

# Python baseline - bad quote (single when double expected)
# v Q001
x = '''
multiline single quotes
'''

y = """
multiline double quotes
"""

# cdef function
cdef void test_cdef():
    # v Q001
    msg = '''
    multiline in cdef
    '''
    
    correct = """
    multiline correct
    """

# cpdef function
cpdef void test_cpdef():
    # v Q001
    msg = '''
    multiline in cpdef
    '''

# cdef class
cdef class TestClass:
    def method(self):
        # def method in cdef class
        # v Q001
        docstring = '''
        multiline docstring
        '''
    
    cdef void c_method(self):
        # cdef method in cdef class
        # v Q001
        msg = '''
        multiline cdef method
        '''
