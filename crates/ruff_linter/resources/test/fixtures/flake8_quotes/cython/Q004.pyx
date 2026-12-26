# Q004: unnecessary-escaped-quote
# Escape not needed when the quote doesn't appear in the string

# Python baseline
x = "bar\'s"  # Q004
y = "bar's"   # Correct - no escape needed

# cdef function
cdef void test_cdef():
    msg1 = "test\'s"  # Q004
    msg2 = "test's"   # Correct

# cpdef function
cpdef void test_cpdef():
    msg1 = "cpdef\'s"  # Q004
    msg2 = "cpdef's"   # Correct

# cdef class
cdef class TestClass:
    def method(self):
        text = "quote\'s"  # Q004
        other = "quote's"  # Correct
    
    cdef void c_method(self):
        text = "cdef\'s"  # Q004
        other = "cdef's"  # Correct
