"""Wait for public indexing results and build PDF search fixtures."""
import time


def until(probe, accepts, description="Search did not settle", *, timeout=30, interval=.075):
    deadline = time.monotonic() + timeout
    while True:
        value = probe()
        if accepts(value):
            return value
        if time.monotonic() >= deadline:
            raise AssertionError((description, value))
        time.sleep(interval)


def pdf(pages, padding=0):
    """Generate a PDF fixture with independent page content streams."""
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>",
               f"<< /Type /Pages /Count {len(pages)} /Kids [{' '.join(f'{4+2*i} 0 R' for i in range(len(pages)))}] >>".encode(),
               b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    for i, line in enumerate(pages):
        stream = line if isinstance(line, bytes) else (f"BT /F1 12 Tf 40 700 Td ({line}) Tj ET".encode() if line else b"")
        objects.extend([f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {5+2*i} 0 R /Resources << /Font << /F1 3 0 R >> >> >>".encode(),
                        f"<< /Length {len(stream)} >>\nstream\n".encode() + stream + b"\nendstream"])
    data = bytearray(b"%PDF-1.4\n")
    offsets = [0]
    for i, obj in enumerate(objects, 1):
        offsets.append(len(data))
        data.extend(f"{i} 0 obj\n".encode() + obj + b"\nendobj\n")
    data.extend(b' ' * padding)
    xref = len(data)
    data.extend(f"xref\n0 {len(offsets)}\n0000000000 65535 f \n".encode())
    for offset in offsets[1:]:
        data.extend(f"{offset:010} 00000 n \n".encode())
    return data + f"trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
