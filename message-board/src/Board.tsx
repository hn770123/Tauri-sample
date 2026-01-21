/**
 * 掲示板画面コンポーネント
 * メッセージの一覧表示と新規投稿機能を提供します。
 */
import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useNavigate } from 'react-router-dom';

/// メッセージの型定義
interface Message {
  id: number;
  content: string;
  author: string;
  created_at: string;
}

export default function Board() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [content, setContent] = useState('');
  const [error, setError] = useState('');
  const navigate = useNavigate();
  const username = localStorage.getItem('username');

  /**
   * コンポーネントマウント時の処理
   * ログインチェックとメッセージの読み込みを行います。
   */
  useEffect(() => {
    if (!username) {
      navigate('/login');
      return;
    }
    fetchMessages();
  }, [username, navigate]);

  /**
   * メッセージ一覧をバックエンドから取得します。
   */
  const fetchMessages = async () => {
    try {
      const msgs = await invoke<Message[]>('get_messages');
      setMessages(msgs);
    } catch (err) {
      setError('メッセージの読み込みに失敗しました: ' + String(err));
    }
  };

  /**
   * 投稿ボタン押下時の処理
   * 新しいメッセージを投稿します。
   * @param e フォームイベント
   */
  const handlePost = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!content) return;
    try {
      await invoke('post_message', { content, author: username });
      setContent('');
      fetchMessages();
    } catch (err) {
      setError('メッセージの投稿に失敗しました: ' + String(err));
    }
  };

  /**
   * ログアウト処理
   * ユーザー情報を削除してログイン画面へ遷移します。
   */
  const handleLogout = () => {
      localStorage.removeItem('username');
      navigate('/login');
  };

  return (
    <div style={{ padding: '2rem', maxWidth: '600px', margin: '0 auto' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <h1>掲示板</h1>
          <button onClick={handleLogout} style={{ padding: '0.5rem' }}>ログアウト</button>
      </div>
      <p>ようこそ, <strong>{username}</strong> さん</p>

      <form onSubmit={handlePost} style={{ marginBottom: '2rem', display: 'flex', gap: '0.5rem' }}>
        <input
          value={content}
          onChange={(e) => setContent(e.target.value)}
          placeholder="メッセージを入力..."
          style={{ flexGrow: 1, padding: '0.5rem' }}
        />
        <button type="submit" style={{ padding: '0.5rem' }}>投稿</button>
      </form>

      {error && <p style={{color: 'red'}}>{error}</p>}

      <div style={{ borderTop: '1px solid #ccc' }}>
        {messages.map((msg) => (
          <div key={msg.id} style={{ borderBottom: '1px solid #eee', padding: '1rem 0' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.9rem', color: '#555', marginBottom: '0.2rem' }}>
                <span style={{ fontWeight: 'bold' }}>{msg.author}</span>
                <span>{msg.created_at}</span>
            </div>
            <div style={{ whiteSpace: 'pre-wrap' }}>{msg.content}</div>
          </div>
        ))}
      </div>
    </div>
  );
}
