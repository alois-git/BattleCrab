package org.l2jmobius;

import java.math.BigInteger;
import java.security.KeyFactory;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.interfaces.RSAPrivateKey;
import java.security.interfaces.RSAPublicKey;
import java.security.spec.RSAKeyGenParameterSpec;

import javax.crypto.Cipher;

import org.l2jmobius.commons.crypt.NewCrypt;
import org.l2jmobius.commons.network.buffer.ReadBuffer;
import org.l2jmobius.commons.network.buffer.WriteBuffer;
import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.network.Encryption;
import org.l2jmobius.loginserver.controller.ScrambledKeyPair;
import org.l2jmobius.loginserver.network.LoginEncryption;

/**
 * Golden-vector generator: runs Mobius CT_0_Interlude's own crypto classes
 * (copied verbatim) on fixed inputs and prints the results as hex, for the
 * Rust port's parity tests.
 */
public class Golden
{
	static String hex(byte[] b)
	{
		final StringBuilder sb = new StringBuilder();
		for (byte x : b)
		{
			sb.append(String.format("%02x", x & 0xff));
		}
		return sb.toString();
	}

	static byte[] seq(int n, int mul, int add)
	{
		final byte[] b = new byte[n];
		for (int i = 0; i < n; i++)
		{
			b[i] = (byte) ((i * mul) + add);
		}
		return b;
	}

	static byte[] unsigned128(BigInteger v)
	{
		byte[] b = v.toByteArray();
		if ((b.length == 129) && (b[0] == 0))
		{
			b = java.util.Arrays.copyOfRange(b, 1, 129);
		}
		final byte[] out = new byte[128];
		System.arraycopy(b, 0, out, 128 - b.length, b.length);
		return out;
	}

	public static void main(String[] args) throws Exception
	{
		// 1. Raw Blowfish (L2J little-endian word order).
		final byte[] bfKey = seq(16, 7, 3);
		final byte[] plain = seq(32, 1, 0);
		final byte[] bf = plain.clone();
		new NewCrypt(bfKey).crypt(bf, 0, bf.length);
		System.out.println("BF_KEY=" + hex(bfKey));
		System.out.println("BF_PLAIN=" + hex(plain));
		System.out.println("BF_CIPHER=" + hex(bf));

		// 2. RSA: key pair + scrambled modulus + a NoPadding credential block.
		final KeyPairGenerator kpg = KeyPairGenerator.getInstance("RSA");
		kpg.initialize(new RSAKeyGenParameterSpec(1024, RSAKeyGenParameterSpec.F4));
		final KeyPair kp = kpg.generateKeyPair();
		final ScrambledKeyPair skp = new ScrambledKeyPair(kp);
		final RSAPublicKey pub = (RSAPublicKey) kp.getPublic();
		final RSAPrivateKey priv = (RSAPrivateKey) kp.getPrivate();
		System.out.println("RSA_N=" + hex(unsigned128(pub.getModulus())));
		System.out.println("RSA_D=" + hex(unsigned128(priv.getPrivateExponent())));
		System.out.println("RSA_SCRAMBLED=" + hex(skp.getScrambledModulus()));
		final byte[] cred = new byte[128];
		System.arraycopy("testuser".getBytes(), 0, cred, 0x5E, 8);
		System.arraycopy("secret".getBytes(), 0, cred, 0x6C, 6);
		final Cipher enc = Cipher.getInstance("RSA/ECB/nopadding");
		enc.init(Cipher.ENCRYPT_MODE, pub);
		final byte[] credCipher = unsigned128(new BigInteger(1, enc.doFinal(cred)));
		final Cipher dec = Cipher.getInstance("RSA/ECB/nopadding");
		dec.init(Cipher.DECRYPT_MODE, priv);
		final byte[] credBack = new byte[128];
		dec.doFinal(credCipher, 0, 128, credBack, 0);
		System.out.println("RSA_CRED_PLAIN=" + hex(cred));
		System.out.println("RSA_CRED_CIPHER=" + hex(credCipher));
		System.out.println("RSA_CRED_DECRYPTED=" + hex(credBack));

		// 3. Login stream: first packet under the static key + XOR pass, then
		//    the session key with checksum.
		final byte[] sessionKey = seq(16, 13, 5);
		final LoginEncryption le = new LoginEncryption();
		le.setKey(sessionKey);
		Rnd.fixedInt = 0x12345678;
		final byte[] initBody = seq(171, 3, 1); // Init is 1+4+4+128+16+16+1 = 170; any size works
		final WriteBuffer w1 = new WriteBuffer(initBody);
		le.encrypt(w1, 0, initBody.length);
		System.out.println("LOGIN_SESSION_KEY=" + hex(sessionKey));
		System.out.println("LOGIN_XOR_KEY=12345678");
		System.out.println("LOGIN_FIRST_PLAIN=" + hex(initBody));
		System.out.println("LOGIN_FIRST_CIPHER=" + hex(w1.bytes()));
		final byte[] ggBody = seq(21, 5, 9);
		final WriteBuffer w2 = new WriteBuffer(ggBody);
		le.encrypt(w2, 0, ggBody.length);
		System.out.println("LOGIN_SECOND_PLAIN=" + hex(ggBody));
		System.out.println("LOGIN_SECOND_CIPHER=" + hex(w2.bytes()));
		// Client -> server: what the client sends is checksum + Blowfish.
		final byte[] clientRaw = new byte[32];
		System.arraycopy(seq(21, 11, 2), 0, clientRaw, 0, 21);
		NewCrypt.appendChecksum(clientRaw, 0, clientRaw.length);
		final byte[] clientPlain = clientRaw.clone();
		new NewCrypt(sessionKey).crypt(clientRaw, 0, clientRaw.length);
		final ReadBuffer r = new ReadBuffer(clientRaw.clone());
		final boolean ok = le.decrypt(r, 0, clientRaw.length);
		System.out.println("LOGIN_CLIENT_CIPHER=" + hex(clientRaw));
		System.out.println("LOGIN_CLIENT_PLAIN=" + hex(clientPlain));
		System.out.println("LOGIN_CLIENT_DECRYPT_OK=" + ok);

		// 4. Game stream XOR cipher: the first encrypt only arms the cipher.
		final byte[] gameKey = new byte[16];
		System.arraycopy(seq(8, 29, 17), 0, gameKey, 0, 8);
		System.arraycopy(new byte[] { (byte) 0xC8, (byte) 0x27, (byte) 0x93, (byte) 0x01, (byte) 0xA1, (byte) 0x6C, (byte) 0x31, (byte) 0x97 }, 0, gameKey, 8, 8);
		final Encryption ge = new Encryption();
		ge.setKey(gameKey);
		System.out.println("GAME_KEY=" + hex(gameKey));
		final byte[] keyPacket = seq(25, 1, 0);
		final WriteBuffer g0 = new WriteBuffer(keyPacket);
		ge.encrypt(g0, 0, keyPacket.length);
		System.out.println("GAME_OUT0_PLAIN=" + hex(keyPacket));
		System.out.println("GAME_OUT0_CIPHER=" + hex(g0.bytes()));
		for (int k = 1; k <= 2; k++)
		{
			final byte[] p = seq(k == 1 ? 10 : 300, 31 + k, k);
			final WriteBuffer g = new WriteBuffer(p);
			ge.encrypt(g, 0, p.length);
			System.out.println("GAME_OUT" + k + "_PLAIN=" + hex(p));
			System.out.println("GAME_OUT" + k + "_CIPHER=" + hex(g.bytes()));
		}
		for (int k = 1; k <= 2; k++)
		{
			final byte[] c = seq(k == 1 ? 7 : 260, 17 + k, 3 * k);
			final ReadBuffer rb = new ReadBuffer(c.clone());
			ge.decrypt(rb, 0, c.length);
			System.out.println("GAME_IN" + k + "_CIPHER=" + hex(c));
			System.out.println("GAME_IN" + k + "_PLAIN=" + hex(rb.a));
		}
	}
}
