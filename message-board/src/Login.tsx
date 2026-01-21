/**
 * ログイン画面コンポーネント
 * ユーザー認証を行います。
 */
import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useNavigate } from 'react-router-dom';

export default function Login() {
  const [username, setUsername] = useState('');
  const [error, setError] = useState('');
  const navigate = useNavigate();

  /**
   * ログインボタン押下時の処理
   * バックエンドのloginコマンドを呼び出します。
   * @param e フォームイベント
   */
  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      // ログインコマンドを呼び出し
      const success = await invoke<boolean>('login', { username });
      if (success) {
        localStorage.setItem('username', username);
        navigate('/board');
      } else {
        setError('ログインに失敗しました。ユーザー名を確認してください。');
      }
    } catch (err) {
      setError('エラーが発生しました: ' + String(err));
    }
  };

  return (
    <div style={{ padding: '2rem', maxWidth: '400px', margin: '0 auto' }}>
      <h1>ログイン</h1>
      <form onSubmit={handleLogin} style={{ display: 'flex', flexDirection: 'column', gap: '1rem' }}>
        <div>
            <label>ユーザー名:</label>
            <input
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              placeholder="admin"
              style={{ padding: '0.5rem', width: '100%' }}
            />
        </div>
        <button type="submit" style={{ padding: '0.5rem' }}>ログイン</button>
      </form>
      {error && <p style={{color: 'red'}}>{error}</p>}
    </div>
  );
}
