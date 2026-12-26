# Python case - for loop with used dummy variable
def test_python():
    my_list = [1, 2, 3]
    for _item in my_list:  # RUF052
        print(_item)

# cdef function - for loop with used dummy variable
cdef void cdef_check():
    cdef list items = [1, 2, 3]
    for _val in items:  # RUF052
        print(_val)

# cpdef function - for loop with used dummy variable
cpdef void cpdef_check():
    data = [4, 5, 6]
    for _index in data:  # RUF052
        print(_index)

# cdef class - method with for loop
cdef class UsedDummyClass:
    def process(self):
        values = [7, 8, 9]
        for _num in values:  # RUF052
            print(_num)

# OK - unused dummy variable
def unused_test():
    for _ in range(5):
        pass
