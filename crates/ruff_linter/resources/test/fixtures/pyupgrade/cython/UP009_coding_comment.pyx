# UP009: UTF8EncodingDeclaration - Encoding declarations are file-level only
# According to PEP 263, encoding declarations must appear in the first or second line
# of the file, before any code. They cannot appear inside functions or classes.
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for unnecessary UTF-8 encoding declarations"

# -*- coding: utf-8 -*-  # UP009
# File-level encoding declaration that should be reported and removed

x = 1
