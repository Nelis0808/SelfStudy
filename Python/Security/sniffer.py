from scapy.all import sniff, get_if_list
from scapy.layers.inet import IP, TCP, UDP

# Toon beschikbare interfaces
print("Available interfaces:")
for i in get_if_list():
    print(" -", i)

# Kies interface (pas dit aan!)
INTERFACE = "Wi-Fi"

def process_packet(pkt):
    # IP packets
    if pkt.haslayer(IP):
        ip = pkt[IP]
        print(f"\n{ip.src} -> {ip.dst}")

        # TCP
        if pkt.haslayer(TCP):
            tcp = pkt[TCP]
            print(f"TCP port: {tcp.sport} -> {tcp.dport}")

        # UDP
        if pkt.haslayer(UDP):
            udp = pkt[UDP]
            print(f"UDP port: {udp.sport} -> {udp.dport}")

    else:
        # fallback (non-IP packets)
        print(pkt.summary())

print(f"\nStarting sniffer on interface: {INTERFACE}\n")

sniff(
    iface=INTERFACE,
    prn=process_packet,
    store=False
)