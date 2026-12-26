# Q003: avoidable-escaped-quote
# Unnecessary escape when using different quote style is simpler

# Python baseline
x = "bar\"s"  # Q003
y = 'bar"s'   # Correct - no escape needed

# cdef function
cdef void test_cdef():
    msg1 = "test\"ing"  # Q003
    msg2 = 'test"ing'   # Correct

# cpdef function
cpdef void test_cpdef():
    msg1 = "cpdef\"test"  # Q003
    msg2 = 'cpdef"test'   # Correct

# cdef class
cdef class TestClass:
    def method(self):
        text = "quote\"here"  # Q003
        other = 'quote"here'  # Correct
    
    cdef void c_method(self):
        text = "cdef\"quote"  # Q003
        other = 'cdef"quote'  # Correct
