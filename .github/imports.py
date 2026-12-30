"""Print the functions that a WebAssembly module imports, one per line."""

import sys

with open(sys.argv[1], "rb") as file:
    data = file.read()
position = 8  # After the magic number and the version.


def number():
    global position
    value = shift = 0
    while True:
        byte = data[position]
        position += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value


def text():
    global position
    length = number()
    position += length
    return data[position - length : position].decode()


while position < len(data):
    section = data[position]
    position += 1
    size = number()
    if section != 2:  # Not the import section.
        position += size
        continue
    for _ in range(number()):
        module, name = text(), text()
        kind = data[position]
        position += 1
        if kind != 0:  # A guest imports only functions.
            sys.exit(f"unsupported import: {module}.{name}")
        number()  # The type of the function.
        print(f"{module}.{name}")
