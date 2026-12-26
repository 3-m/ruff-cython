# The TD rules read comments, so each case is marked from the line below it: a trailing
# marker would be part of the comment under test. None of the markers looks like an issue
# link, so they don't satisfy TD003.

# Python baseline context - correct format and violations
def python_def():  # Python baseline function
    # TODO(author): this is correct
    # ^ TD003
    # FIXME(author): invalid tag
    # ^ TD001, TD003
    pass

class PythonClass:  # Python baseline class
    """A Python class for baseline testing."""
    # TODO: missing author
    # ^ TD002, TD003

    def method(self):
        pass

# Negative case - should not be reported
x = 1  # regular comment
# This is just text, not a TODO
# TODO(author): followed by an issue link
# https://github.com/astral-sh/ruff/issues/1

# cdef function context
cdef int cdef_func():
    """Test cdef function."""
    # FIXME(author): invalid tag in cdef
    # ^ TD001, TD003
    # TODO: missing author in cdef
    # ^ TD002, TD003
    # TODO(author): missing link
    # ^ TD003
    # TODO author no colon
    # ^ TD002, TD003, TD004
    # TODO(author):
    # ^ TD003, TD005
    # todo(author): invalid cap
    # ^ TD003, TD006
    # TODO(author):no space
    # ^ TD003, TD007
    return 42

# cpdef function context
cpdef int cpdef_func():
    """Test cpdef function."""
    # FIXME(author): invalid tag in cpdef
    # ^ TD001, TD003
    # TODO: missing author in cpdef
    # ^ TD002, TD003
    # TODO(author): missing link
    # ^ TD003
    # TODO author no colon
    # ^ TD002, TD003, TD004
    # TODO(author):
    # ^ TD003, TD005
    # todo(author): invalid cap
    # ^ TD003, TD006
    # TODO(author):no space
    # ^ TD003, TD007
    return 42

# cdef class context
cdef class MyClass:
    """Test cdef class."""
    # FIXME(author): invalid tag in cdef class
    # ^ TD001, TD003
    # TODO: missing author in cdef class
    # ^ TD002, TD003
    # TODO(author): missing link in cdef class
    # ^ TD003
    # TODO author no colon in cdef class
    # ^ TD002, TD003, TD004
    # TODO(author):
    # ^ TD003, TD005
    # todo(author): invalid cap
    # ^ TD003, TD006
    # TODO(author):no space
    # ^ TD003, TD007

    cdef int value

    cdef int cdef_method(self):
        """Test cdef method."""
        # FIXME(author): in cdef method
        # ^ TD001, TD003
        return self.value

    cpdef int cpdef_method(self):
        """Test cpdef method."""
        # FIXME(author): in cpdef method
        # ^ TD001, TD003
        return self.value

    def def_method(self):
        """Test def method in cdef class."""
        # FIXME(author): in def method
        # ^ TD001, TD003
        pass
