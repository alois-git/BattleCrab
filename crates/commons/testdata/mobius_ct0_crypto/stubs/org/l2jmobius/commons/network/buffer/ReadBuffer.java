package org.l2jmobius.commons.network.buffer;
/** Test stub: byte-array view with Mobius's indexed accessors. */
public class ReadBuffer {
	public final byte[] a; public int lim;
	public ReadBuffer(byte[] a) { this.a = a; this.lim = a.length; }
	public byte readByte(int index) { return a[index]; }
	public void writeByte(int index, byte value) { a[index] = value; }
	public int limit() { return lim; }
	public void limit(int n) { lim = n; }
}
