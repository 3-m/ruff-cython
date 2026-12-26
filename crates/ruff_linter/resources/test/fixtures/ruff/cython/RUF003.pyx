# RUF003: ambiguous-unicode-character-comment
# The rule reads comments, so each case is marked from the line below it: a trailing marker
# would be part of the comment under test.

# Python baseline
value = "а"  # а (Cyrillic 'a')
# ^ RUF001, RUF003

# cdef function
cdef bytes cdef_func():
    # а (Cyrillic 'a')
    # ^ RUF003
    return b"test"

# cpdef function
cpdef bytes cpdef_func():
    # а (Cyrillic 'a')
    # ^ RUF003
    return b"test"

# cdef class
cdef class MyClass:
    # а (Cyrillic 'a') in the class body
    # ^ RUF003
    cdef int field

    def method(self):
        # а (Cyrillic 'a')
        # ^ RUF003
        return None

    cdef int c_method(self):
        # а (Cyrillic 'a')
        # ^ RUF003
        return 0

# Negative case - no ambiguous characters
normal = "a"  # Regular comment
