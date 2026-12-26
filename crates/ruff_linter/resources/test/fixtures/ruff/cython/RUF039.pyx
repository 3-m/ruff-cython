import re

# Python case: string with escape sequences, not raw
re.compile('single\n')  # RUF039
re.search('double\t', 'test')  # RUF039

# cdef function
cdef object compile_regex():
    return re.compile('pattern\d+')  # RUF039

# cpdef function
cpdef object cpdef_regex():
    return re.compile('escape\n')  # RUF039

# cdef class
cdef class RegexClass:
    def compile(self):
        return re.compile('test\s')  # RUF039

# OK: raw string
re.compile(r'single\n')
re.match(r'pattern\d+')
